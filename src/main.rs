use slint::ComponentHandle;

slint::include_modules!();

mod terminal;

fn main() -> Result<(), slint::PlatformError> {
    slint::BackendSelector::new().select()?;
    slint::set_xdg_app_id("net.mistyhome.MistyConsole")?;

    let ui = MainWindow::new()?;
    ui.show()?;

    let _terminal = match terminal::attach(&ui) {
        Ok(session) => Some(session),
        Err(error) => {
            ui.set_terminal_error(format!("Terminal error: {error}").into());
            None
        }
    };

    slint::run_event_loop()
}
