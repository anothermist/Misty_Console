use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use gtk4 as gtk;
use vte4::prelude::*;

fn active_terminal(notebook: &gtk::Notebook) -> Option<vte4::Terminal> {
    let page = notebook.current_page()?;
    notebook.nth_page(Some(page))?.downcast().ok()
}

fn add_terminal(notebook: &gtk::Notebook) {
    let terminal = vte4::Terminal::new();

    terminal.set_hexpand(true);
    terminal.set_vexpand(true);
    terminal.set_scrollback_lines(10000);
    terminal.set_allow_hyperlink(true);

    terminal.set_colors(
        Some(&gdk::RGBA::new(0.85, 0.85, 0.85, 1.0)),
        Some(&gdk::RGBA::new(0.05, 0.06, 0.07, 1.0)),
        &[],
    );

    terminal.set_font(Some(&gtk::pango::FontDescription::from_string(
        "Monospace 11",
    )));

    let label = gtk::Label::new(Some("Local"));
    label.set_width_request(100);

    let page = notebook.append_page(&terminal, Some(&label));
    notebook.set_tab_reorderable(&terminal, true);
    notebook.set_current_page(Some(page));

    let weak_notebook = notebook.downgrade();

    terminal.connect_child_exited(move |terminal, _| {
        if let Some(notebook) = weak_notebook.upgrade() {
            if let Some(page) = notebook.page_num(terminal) {
                notebook.remove_page(Some(page));
            }
        }
    });

    let home = std::env::var("HOME").ok();
    let weak_terminal = terminal.downgrade();

    terminal.spawn_async(
        vte4::PtyFlags::DEFAULT,
        home.as_deref(),
        &["/bin/bash", "-l"],
        &[],
        glib::SpawnFlags::DEFAULT,
        || {},
        -1,
        None::<&gio::Cancellable>,
        move |result| {
            if let Err(error) = result {
                eprintln!("Terminal spawn failed: {error}");

                if let Some(terminal) = weak_terminal.upgrade() {
                    terminal.feed(format!("Spawn failed: {error}\r\n").as_bytes());
                }
            }
        },
    );

    terminal.grab_focus();
}

fn build_ui(app: &gtk::Application) {
    let css = gtk::CssProvider::new();

    css.load_from_data(
        "
        notebook > header {
            padding: 0;
            margin: 0;
        }

        notebook > header > tabs > tab {
            min-width: 100px;
            min-height: 24px;
            padding: 0;
            margin: 0 2px 0 0;
        }

        button.command {
            min-width: 120px;
            min-height: 24px;
            padding: 0;
            margin: 0;
            border-radius: 2px;
        }
        ",
    );

    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().expect("No display"),
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Misty_Terminal")
        .default_width(1920)
        .default_height(1080)
        .build();

    let layout = gtk::Box::new(gtk::Orientation::Vertical, 2);

    layout.set_margin_top(2);
    layout.set_margin_bottom(2);
    layout.set_margin_start(2);
    layout.set_margin_end(2);

    let notebook = gtk::Notebook::new();
    notebook.set_hexpand(true);
    notebook.set_vexpand(true);
    notebook.set_scrollable(true);
    notebook.set_show_border(false);

    let commands = gtk::Box::new(gtk::Orientation::Horizontal, 2);
    commands.set_homogeneous(true);
    commands.set_halign(gtk::Align::Start);

    let actions: [(&str, &[u8]); 4] = [
        ("New tab", b""),
        ("Clear", b"clear\n"),
        ("Ctrl+C", b"\x03"),
        ("SSH", b"ssh "),
    ];

    for (name, command) in actions {
        let button = gtk::Button::with_label(name);
        button.add_css_class("command");
        button.set_focus_on_click(false);

        let notebook = notebook.clone();

        button.connect_clicked(move |_| {
            if name == "New tab" {
                add_terminal(&notebook);
            } else if let Some(terminal) = active_terminal(&notebook) {
                terminal.feed_child(command);
                terminal.grab_focus();
            }
        });

        commands.append(&button);
    }

    layout.append(&notebook);
    layout.append(&commands);

    window.set_child(Some(&layout));

    add_terminal(&notebook);

    window.present();
}

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("net.mistyhome.MistyTerminal")
        .build();

    app.connect_activate(build_ui);
    app.run()
}
