//! Wayland automatic paste through the RemoteDesktop portal, with keyboard-only consent.
use std::{cell::RefCell, rc::Rc, time::Duration};

use ashpd::desktop::{
    Session,
    clipboard::{Clipboard, SetSelectionOptions},
    remote_desktop::{DeviceType, KeyState, RemoteDesktop, SelectDevicesOptions},
};
use futures_util::{
    FutureExt, StreamExt,
    future::{AbortHandle, Abortable},
};

pub enum State {
    Unavailable,
    Available(Rc<RemoteDesktop>),
    Requesting,
    Ready(Rc<Keyboard>),
    Denied(Rc<RemoteDesktop>),
}

pub async fn probe() -> State {
    if let Ok(portal) = RemoteDesktop::new().await
        && portal
            .available_device_types()
            .await
            .is_ok_and(|types| types.contains(DeviceType::Keyboard))
    {
        State::Available(Rc::new(portal))
    } else {
        State::Unavailable
    }
}

pub async fn clipboard() -> Option<Clipboard> {
    let clipboard = Clipboard::new().await.ok()?;
    // Older portal implementations may still construct a proxy for an absent interface.
    clipboard.get_property::<u32>("version").await.ok()?;
    Some(clipboard)
}

pub struct Keyboard {
    pub portal: Rc<RemoteDesktop>,
    session: Session<RemoteDesktop>,
    closed_watch: RefCell<Option<AbortHandle>>,
    pub clipboard: Option<Clipboard>,
    content: RefCell<Vec<(String, Vec<u8>)>>,
}

impl Keyboard {
    pub async fn authorize(portal: Rc<RemoteDesktop>, request_clipboard: bool) -> Result<Option<Self>, ashpd::Error> {
        let session = portal.create_session(Default::default()).await?;
        let mut clipboard = if request_clipboard { clipboard().await } else { None };
        let result = async {
            portal
                .select_devices(
                    &session,
                    SelectDevicesOptions::default().set_devices(Some(DeviceType::Keyboard.into())),
                )
                .await?
                .response()?;
            if let Some(candidate) = &clipboard
                && let Err(e) = candidate.request(&session, Default::default()).await
            {
                eprintln!("Clipboard portal unavailable: {e}");
                clipboard = None;
            }
            let response = portal.start(&session, None, Default::default()).await?.response()?;
            Ok((
                response.devices().contains(DeviceType::Keyboard),
                response.is_clipboard_enabled(),
            ))
        }
        .await;
        if let Ok((true, enabled)) = result {
            return Ok(Some(Self {
                portal,
                session,
                closed_watch: RefCell::new(None),
                clipboard: clipboard.filter(|_| enabled),
                content: RefCell::default(),
            }));
        }
        let _ = session.close().await;
        result.map(|_| None)
    }

    pub async fn restore(&self, payload: crate::app::Payload) -> Result<(), ashpd::Error> {
        let mut data = crate::wayland::data(payload);
        if let Some((_, text)) = data.first().filter(|(mime, _)| mime == crate::wayland::TEXT) {
            let text = text.clone();
            data.push(("text/plain".into(), text.clone()));
            data.push(("UTF8_STRING".into(), text));
        }
        let previous = self.content.replace(data);
        let types: Vec<_> = self.content.borrow().iter().map(|(mime, _)| mime.clone()).collect();
        let types: Vec<_> = types.iter().map(String::as_str).collect();
        let result = self
            .clipboard
            .as_ref()
            .unwrap()
            .set_selection(&self.session, SetSelectionOptions::default().set_mime_types(&types))
            .await;
        if result.is_err() {
            self.content.replace(previous);
        }
        result
    }

    pub async fn watch_clipboard(
        &self,
        on_copy: impl Fn(String, Option<String>),
        on_image: impl Fn(Vec<u8>),
    ) -> Result<(), ashpd::Error> {
        use fastclipboard_core::history::{MAX_IMAGE_BYTES, MAX_ITEM_BYTES};
        use futures_lite::io::{AsyncReadExt, AsyncWriteExt};
        let clipboard = self.clipboard.as_ref().unwrap();
        let owners = clipboard.receive_selection_owner_changed::<RemoteDesktop>().await?;
        let transfers = clipboard.receive_selection_transfer::<RemoteDesktop>().await?;
        futures_util::pin_mut!(owners, transfers);
        loop {
            futures_util::select! {
                event = owners.next().fuse() => {
                    let Some((session, event)) = event else { break };
                    if event.session_is_owner() == Some(true) { continue; }
                    let Some((mime, html)) = crate::wayland::formats(event.mime_types()) else { continue };
                    let session = &session;
                    let read = |mime, limit| async move {
                        let fd = clipboard.selection_read(session, mime).await.ok()?;
                        let file = std::fs::File::from(std::os::fd::OwnedFd::from(fd));
                        let mut bytes = Vec::new();
                        async_io::Async::new(file).ok()?.take(limit as u64 + 1).read_to_end(&mut bytes).await.ok()?;
                        (bytes.len() <= limit).then_some(bytes)
                    };
                    if mime == "image/png" {
                        if let Some(data) = read(mime, MAX_IMAGE_BYTES).await { on_image(data); }
                    } else if let Some(data) = read(mime, MAX_ITEM_BYTES).await {
                        let html = if html { read("text/html", MAX_ITEM_BYTES).await.map(|b| crate::x11::decode_html(&b)) } else { None };
                        on_copy(String::from_utf8_lossy(&data).into_owned(), html);
                    }
                },
                event = transfers.next().fuse() => {
                    let Some((session, mime, serial)) = event else { break };
                    let data = self.content.borrow().iter().find(|(m, _)| *m == mime).map(|(_, data)| data.clone());
                    let success = if let Some(data) = data {
                        match clipboard.selection_write(&session, serial).await {
                            Ok(fd) => {
                                let file = std::fs::File::from(std::os::fd::OwnedFd::from(fd));
                                match async_io::Async::new(file) {
                                    Ok(mut file) => file.write_all(&data).await.is_ok(),
                                    Err(_) => false,
                                }
                            },
                            Err(_) => false,
                        }
                    } else { false };
                    clipboard.selection_write_done(&session, serial, success).await?;
                }
            }
        }
        Ok(())
    }

    pub async fn wait_closed(&self) -> bool {
        let (handle, registration) = AbortHandle::new_pair();
        self.closed_watch.replace(Some(handle));
        Abortable::new(
            async {
                if let Ok(closed) = self.session.receive_closed().await {
                    futures_util::pin_mut!(closed);
                    closed.next().await.is_some()
                } else {
                    false
                }
            },
            registration,
        )
        .await
        .unwrap_or(false)
    }

    pub async fn close(&self) {
        if let Some(handle) = self.closed_watch.borrow_mut().take() {
            handle.abort();
        }
        let _ = self.session.close().await;
    }

    pub async fn paste(&self, still_hidden: impl Fn() -> bool) -> Result<(), ashpd::Error> {
        const CTRL: i32 = 0xffe3;
        const V: i32 = b'v' as i32;
        let key = |symbol, state| {
            self.portal
                .notify_keyboard_keysym(&self.session, symbol, state, Default::default())
        };
        if !still_hidden() {
            return Ok(());
        }
        if let Err(error) = key(CTRL, KeyState::Pressed).await {
            let _ = key(CTRL, KeyState::Released).await;
            return Err(error);
        }
        async_io::Timer::after(Duration::from_millis(15)).await;
        let result = if still_hidden() {
            let pressed = key(V, KeyState::Pressed).await;
            async_io::Timer::after(Duration::from_millis(15)).await;
            let released = key(V, KeyState::Released).await;
            pressed.and(released)
        } else {
            Ok(())
        };
        async_io::Timer::after(Duration::from_millis(15)).await;
        // Release Control even when an intervening event fails or the picker reopens.
        let released = key(CTRL, KeyState::Released).await;
        result.and(released)
    }
}
