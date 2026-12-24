//! Native clipboard history through the compositor's data-control protocol.
use std::{
    io::Read,
    sync::atomic::{AtomicU64, Ordering},
};

use fastclipboard_core::history::{MAX_IMAGE_BYTES, MAX_ITEM_BYTES};
use wl_clipboard_rs::{copy, paste, watch};

use crate::app::Payload;

const OWN: &str = "application/x-fastclipboard-restored-";
pub const TEXT: &str = "text/plain;charset=utf-8";

pub fn is_session() -> bool {
    std::env::var("XDG_SESSION_TYPE").is_ok_and(|t| t == "wayland") || std::env::var_os("WAYLAND_DISPLAY").is_some()
}

pub fn watcher() -> Option<watch::Watcher> {
    watch::Watcher::new(watch::ClipboardType::Regular, paste::Seat::Unspecified).ok()
}

pub fn formats(types: &[String]) -> Option<(&str, bool)> {
    if types
        .iter()
        .any(|t| t == "x-kde-passwordManagerHint" || t.starts_with(OWN))
    {
        return None;
    }
    for mime in [TEXT, "UTF8_STRING", "text/plain", "TEXT"] {
        if types.iter().any(|t| t == mime) {
            return Some((mime, types.iter().any(|t| t == "text/html")));
        }
    }
    types.iter().any(|t| t == "image/png").then_some(("image/png", false))
}

pub fn start(on_copy: impl Fn(String, Option<String>) + Send + 'static, on_image: impl Fn(Vec<u8>) + Send + 'static) {
    std::thread::spawn(move || {
        let Some(mut watcher) = watcher() else { return };
        while let Ok(Some(event)) = watcher.next_event() {
            let watch::ClipboardEvent::Changed {
                mime_types, mut offer, ..
            } = event
            else {
                continue;
            };
            let Some((mime, html)) = formats(&mime_types) else {
                continue;
            };
            let mut read = |mime: &str, limit: usize| {
                let mut data = Vec::new();
                offer
                    .receive(mime)
                    .ok()?
                    .take(limit as u64 + 1)
                    .read_to_end(&mut data)
                    .ok()?;
                (data.len() <= limit).then_some(data)
            };
            if mime == "image/png" {
                if let Some(data) = read(mime, MAX_IMAGE_BYTES) {
                    on_image(data);
                }
            } else if let Some(data) = read(mime, MAX_ITEM_BYTES) {
                let html = if html {
                    read("text/html", MAX_ITEM_BYTES).map(|b| crate::x11::decode_html(&b))
                } else {
                    None
                };
                on_copy(String::from_utf8_lossy(&data).into_owned(), html);
            }
        }
    });
}

pub fn data(payload: Payload) -> Vec<(String, Vec<u8>)> {
    match payload {
        Payload::Text(text, html) => {
            let mut data = vec![(TEXT.into(), text.into_bytes())];
            if let Some(html) = html {
                data.push(("text/html".into(), html.into_bytes()));
            }
            data
        }
        Payload::Image(png) => vec![("image/png".into(), png)],
    }
}

pub fn restore(payload: Payload) -> bool {
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let marker = format!("{OWN}{}-{}", std::process::id(), SERIAL.fetch_add(1, Ordering::Relaxed));
    let mut sources: Vec<_> = data(payload)
        .into_iter()
        .map(|(mime, bytes)| copy::MimeSource {
            source: copy::Source::Bytes(bytes.into_boxed_slice()),
            mime_type: if mime == TEXT {
                copy::MimeType::Text
            } else {
                copy::MimeType::Specific(mime)
            },
        })
        .collect();
    sources.push(copy::MimeSource {
        source: copy::Source::Bytes(Box::new([])),
        mime_type: copy::MimeType::Specific(marker.clone()),
    });
    if let Err(e) = copy::Options::new().copy_multi(sources) {
        eprintln!("Wayland clipboard: {e}");
        return false;
    }
    // The serving thread may not have flushed the selection when copy_multi returns.
    for _ in 0..5 {
        if paste::get_mime_types(paste::ClipboardType::Regular, paste::Seat::Unspecified)
            .is_ok_and(|types| types.contains(&marker))
        {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_formats() {
        let types = |values: &[&str]| values.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(formats(&types(&[TEXT, "text/html", "image/png"])), Some((TEXT, true)));
        assert_eq!(formats(&types(&["image/png"])), Some(("image/png", false)));
        assert_eq!(formats(&types(&[TEXT, "x-kde-passwordManagerHint"])), None);
        assert_eq!(formats(&types(&[TEXT, "application/x-fastclipboard-restored-1"])), None);
    }
}
