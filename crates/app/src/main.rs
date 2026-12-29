use fastclipboard_core::settings::Settings;
use slint::ComponentHandle;

slint::include_modules!();

mod app;
mod autostart;
mod fixtures;
mod images;
mod instance;
mod ocr;
mod portal;
mod tray;
mod wayland;
mod x11;

/// What this launch asks of a running instance: `--toggle` flips the popup, `--prefs` opens the preferences, a plain
/// start opens the popup.
pub fn command() -> &'static str {
    let mut args = std::env::args().skip(1);
    match args.find(|a| a == "--toggle" || a == "--prefs").as_deref() {
        Some("--toggle") => "toggle",
        Some(_) => "prefs",
        None => "show",
    }
}

fn shortcut_command() -> Option<String> {
    if let Ok(id) = std::env::var("FLATPAK_ID") {
        return Some(format!("flatpak run {id} --toggle"));
    }
    let path = autostart::exe()?;
    Some(format!("'{}' --toggle", path.replace('\'', "'\\''")))
}

fn main() {
    if std::env::args().skip(1).any(|a| a == "-V" || a == "--version") {
        return println!("fastclipboard {}", env!("CARGO_PKG_VERSION"));
    }
    // Fixtures never talk to a real running instance (scripts/ui-snapshot.sh).
    if fixtures::mode().is_none() && instance::send(command()) {
        return;
    }
    // Forced so the 100 MB GL renderer is never pulled in by accident.
    let wayland = fixtures::mode().is_none() && wayland::is_session();
    let data_control = wayland && wayland::watcher().is_some();
    let mut builder = slint::winit_030::winit::event_loop::EventLoop::with_user_event();
    // On Wayland, DISPLAY can point to an XWayland server the sandbox cannot reach.
    if fixtures::mode().is_some()
        || (!data_control
            && std::env::var_os("DISPLAY").is_some()
            && (!wayland || x11rb::rust_connection::RustConnection::connect(None).is_ok()))
    {
        use slint::winit_030::winit::platform::x11::EventLoopBuilderExtX11;
        builder.with_x11();
    }
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("software".into())
        .with_winit_event_loop_builder(builder)
        .select()
        .expect("cannot start the Slint software renderer");

    // Fixtures must not read (or, for an invalid file, rename) the real settings.
    let settings = if fixtures::mode().is_some() {
        Settings::default()
    } else {
        Settings::load()
    };
    let ui = Main::new().unwrap();
    if let Some(command) = shortcut_command() {
        ui.set_shortcut_command(command.into());
    }
    apply_language(&settings);
    ui.set_color_scheme_index(app::theme_index(&settings.theme));
    ui.window()
        .set_size(slint::LogicalSize::new(settings.width as f32, settings.height as f32));

    // With fixtures (scripts/ui-snapshot.sh) the real history and clipboard are never touched.
    if let Some(mode) = fixtures::mode() {
        if let Ok(theme) = std::env::var("FASTCLIPBOARD_THEME") {
            ui.set_color_scheme_index(app::theme_index(&theme));
        }
        fixtures::apply(&ui, mode);
        ui.show().unwrap();
        return slint::run_event_loop_until_quit().unwrap();
    }
    app::run(ui, settings, wayland, data_control);
}

/// Switches the UI language in place; one without a translation falls back to the English source strings.
fn apply_language(settings: &Settings) {
    if slint::select_bundled_translation(&language(settings)).is_err() {
        let _ = slint::select_bundled_translation("");
    }
}

/// `settings.language`, or the system locale (`LC_ALL`/`LC_MESSAGES`/`LANGUAGE`/`LANG`, minus `.UTF-8`).
fn language(settings: &Settings) -> String {
    if !settings.language.is_empty() {
        return settings.language.clone();
    }
    ["LC_ALL", "LC_MESSAGES", "LANGUAGE", "LANG"]
        .iter()
        .filter_map(|v| std::env::var(v).ok())
        .find(|v| !v.is_empty())
        .map(|v| v.split(['.', ':']).next().unwrap_or("").to_string())
        .unwrap_or_default()
}
