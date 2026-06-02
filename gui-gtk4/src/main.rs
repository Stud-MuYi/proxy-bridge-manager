use proxy_bridge_core::{i18n, proxy};

use gtk::prelude::*;
use gtk::{Align, Box as GtkBox, Button, CheckButton, CssProvider, Entry, Label, ListBox, Orientation, Switch};
use std::cell::RefCell;
use std::rc::Rc;

use i18n::Strings;
use proxy::{ProxyConfig, ProxyType};

type HandlerCells = Rc<RefCell<Vec<Rc<RefCell<Option<glib::signal::SignalHandlerId>>>>>>;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Component {
    Terminal,
    Gnome,
    Apt,
    Snap,
    Git,
}

impl Component {
    fn all() -> &'static [Component] {
        &[Component::Terminal, Component::Gnome, Component::Apt, Component::Snap, Component::Git]
    }

    fn label(&self, i18n: &Strings) -> &'static str {
        match self {
            Component::Terminal => i18n.comp_terminal(),
            Component::Gnome => i18n.comp_gnome(),
            Component::Apt => i18n.comp_apt(),
            Component::Snap => i18n.comp_snap(),
            Component::Git => i18n.comp_git(),
        }
    }

    fn is_enabled(&self) -> bool {
        match self {
            Component::Terminal => proxy::bashrc::is_enabled(),
            Component::Gnome => proxy::gnome::is_enabled(),
            Component::Apt => proxy::apt::is_enabled(),
            Component::Snap => proxy::snap::is_enabled(),
            Component::Git => proxy::git::is_enabled(),
        }
    }

    fn enable(&self, config: &ProxyConfig) -> Result<(), String> {
        match self {
            Component::Terminal => proxy::bashrc::enable(config),
            Component::Gnome => proxy::gnome::enable(config),
            Component::Apt => proxy::apt::enable(config),
            Component::Snap => proxy::snap::enable(config),
            Component::Git => proxy::git::enable(config),
        }
    }

    fn disable(&self, config: &ProxyConfig) -> Result<(), String> {
        match self {
            Component::Terminal => proxy::bashrc::disable(),
            Component::Gnome => proxy::gnome::disable(),
            Component::Apt => proxy::apt::disable(config),
            Component::Snap => proxy::snap::disable(config),
            Component::Git => proxy::git::disable(),
        }
    }

    fn is_privileged(&self) -> bool {
        matches!(self, Component::Apt | Component::Snap)
    }
}

fn is_dark_theme() -> bool {
    if let Some(display) = gtk::gdk::Display::default() {
        let settings = gtk::Settings::for_display(&display);
        if let Some(name) = settings.property::<Option<String>>("gtk-theme-name") {
            let lower = name.to_lowercase();
            return lower.contains("dark") || lower.contains("noir");
        }
    }
    false
}

fn apply_theme(dark: bool) {
    let css = if dark {
        ".title-label { color: #e0e0e0; }"
    } else {
        ".title-label { color: #2c2c2c; }"
    };
    let provider = CssProvider::new();
    provider.load_from_data(css);
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

fn build_ui(app: &gtk::Application, i18n: Strings) {
    let i18n = Rc::new(i18n);

    let dark = is_dark_theme();
    apply_theme(dark);

    let window = gtk::ApplicationWindow::new(app);
    window.set_title(Some(i18n.app_title()));
    window.set_default_size(480, 420);
    window.set_icon_name(Some("proxy-bridge-manager"));

    let main_box = GtkBox::new(Orientation::Vertical, 8);
    main_box.set_margin_top(16);
    main_box.set_margin_bottom(16);
    main_box.set_margin_start(16);
    main_box.set_margin_end(16);

    let header = Label::new(None);
    header.set_markup(&format!("<b><big>{}</big></b>", i18n.header()));
    main_box.append(&header);

    let config_grid = gtk::Grid::new();
    config_grid.set_column_spacing(12);
    config_grid.set_row_spacing(8);

    let host_label = Label::new(Some(i18n.host_label()));
    host_label.set_halign(Align::End);
    let host_entry = Entry::new();
    host_entry.set_text("10.211.55.2");
    host_entry.set_hexpand(true);

    let port_label = Label::new(Some(i18n.port_label()));
    port_label.set_halign(Align::End);
    let port_entry = Entry::new();
    port_entry.set_text("7890");
    port_entry.set_width_chars(8);

    let type_label = Label::new(Some(i18n.type_label()));
    type_label.set_halign(Align::End);
    let type_box = GtkBox::new(Orientation::Horizontal, 8);
    let http_radio = CheckButton::with_label("HTTP");
    let socks_radio = CheckButton::with_label("SOCKS5");
    socks_radio.set_group(Some(&http_radio));
    http_radio.set_active(true);
    type_box.append(&http_radio);
    type_box.append(&socks_radio);

    config_grid.attach(&host_label, 0, 0, 1, 1);
    config_grid.attach(&host_entry, 1, 0, 3, 1);
    config_grid.attach(&port_label, 0, 1, 1, 1);
    config_grid.attach(&port_entry, 1, 1, 1, 1);
    config_grid.attach(&type_label, 2, 1, 1, 1);
    config_grid.attach(&type_box, 3, 1, 1, 1);

    main_box.append(&config_grid);

    let btn_box = GtkBox::new(Orientation::Horizontal, 8);
    btn_box.set_halign(Align::Center);
    let btn_all_on = Button::with_label(i18n.btn_enable_all());
    btn_all_on.set_width_request(160);
    let btn_all_off = Button::with_label(i18n.btn_disable_all());
    btn_all_off.set_width_request(160);
    btn_box.append(&btn_all_on);
    btn_box.append(&btn_all_off);
    main_box.append(&btn_box);

    let sep = gtk::Separator::new(Orientation::Horizontal);
    main_box.append(&sep);

    let list_box = ListBox::new();
    list_box.set_selection_mode(gtk::SelectionMode::None);

    let mut switches = Vec::new();
    for comp in Component::all() {
        let row_box = GtkBox::new(Orientation::Horizontal, 12);
        row_box.set_margin_top(6);
        row_box.set_margin_bottom(6);
        row_box.set_margin_start(12);
        row_box.set_margin_end(12);

        let label = Label::new(Some(comp.label(&i18n)));
        label.set_halign(Align::Start);
        label.set_hexpand(true);

        let sw = Switch::new();
        sw.set_active(comp.is_enabled());
        sw.set_halign(Align::End);

        row_box.append(&label);
        row_box.append(&sw);

        list_box.append(&row_box);
        switches.push(sw);
    }

    main_box.append(&list_box);

    let status_label = Label::new(None);
    status_label.set_halign(Align::Start);
    main_box.append(&status_label);

    window.set_child(Some(&main_box));

    let switches_rc = Rc::new(RefCell::new(switches.clone()));
    let status_rc = Rc::new(RefCell::new(status_label.clone()));
    let i18n_rc = i18n.clone();

    let build_config = {
        let host_entry = host_entry.clone();
        let port_entry = port_entry.clone();
        let http_radio = http_radio.clone();
        move || {
            let host = host_entry.text().to_string();
            let port: u16 = port_entry.text().to_string().parse().unwrap_or(7890);
            let proxy_type = if http_radio.is_active() {
                ProxyType::Http
            } else {
                ProxyType::Socks5
            };
            ProxyConfig { host, port, proxy_type }
        }
    };

    let update_status = {
        let status_rc = status_rc.clone();
        let switches_rc = switches_rc.clone();
        let i18n_rc = i18n_rc.clone();
        move || {
            let sws = switches_rc.borrow();
            let count = sws.iter().filter(|sw| sw.is_active()).count();
            status_rc.borrow().set_text(&i18n_rc.status_fmt(count));
        }
    };
    update_status();

    let handler_cells: HandlerCells = Rc::new(RefCell::new(Vec::new()));

    for (i, comp) in Component::all().iter().enumerate() {
        let sw = switches[i].clone();
        let update_status = update_status.clone();
        let build_config = build_config.clone();
        let i18n_rc = i18n_rc.clone();
        let window = window.clone();
        let comp = *comp;

        let hid_cell: Rc<RefCell<Option<glib::signal::SignalHandlerId>>> =
            Rc::new(RefCell::new(None));

        // Guard prevents the async set_active() from re-triggering this callback
        let guard = Rc::new(std::cell::Cell::new(false));
        let guard_inner = guard.clone();

        let handler_id = sw.connect_state_set(move |sw, active| {
            // Always let GTK handle the visual transition
            if guard_inner.get() {
                return glib::Propagation::Proceed;
            }

            let sw = sw.clone();
            let update_status = update_status.clone();
            let build_config = build_config.clone();
            let i18n_rc = i18n_rc.clone();
            let window = window.clone();
            let guard = guard_inner.clone();

            glib::spawn_future_local(async move {
                let config = build_config();
                let mut done = false;

                while !done {
                    let result = if active {
                        comp.enable(&config)
                    } else {
                        comp.disable(&config)
                    };

                    match result {
                        Ok(()) => {
                            done = true;
                        }
                        Err(e) => {
                            eprintln!("Error toggling {:?}: {}", comp, e);
                            let msg = if active {
                                i18n_rc.err_enable_fmt(comp.label(&i18n_rc), &e)
                            } else {
                                i18n_rc.err_disable_fmt(comp.label(&i18n_rc), &e)
                            };
                            let dialog = gtk::MessageDialog::builder()
                                .modal(true)
                                .message_type(gtk::MessageType::Error)
                                .text(&msg)
                                .transient_for(&window)
                                .build();
                            dialog.add_button(i18n_rc.btn_cancel(), gtk::ResponseType::Cancel);
                            dialog.add_button(i18n_rc.btn_retry(), gtk::ResponseType::Ok);
                            let resp = dialog.run_future().await;
                            dialog.close();
                            if resp == gtk::ResponseType::Ok {
                                continue;
                            }
                            // Cancel: revert switch to actual state
                            let actual = comp.is_enabled();
                            guard.set(true);
                            sw.set_state(actual);
                            sw.set_active(actual);
                            guard.set(false);
                            done = true;
                        }
                    }
                }

                update_status();
            });

            glib::Propagation::Proceed
        });

        *hid_cell.borrow_mut() = Some(handler_id);
        handler_cells.borrow_mut().push(hid_cell);
    }

    {
        let switches_rc = switches_rc.clone();
        let update_status = update_status.clone();
        let build_config = build_config.clone();
        let i18n_rc = i18n_rc.clone();
        let handler_cells = handler_cells.clone();
        let window = window.clone();

        btn_all_on.connect_clicked(move |_| {
            let config = build_config();
            let sws = switches_rc.borrow();

            for (i, comp) in Component::all().iter().enumerate() {
                if !comp.is_privileged() && !sws[i].is_active() {
                    let _ = comp.enable(&config);
                }
            }

            let mut batch_actions: Vec<&str> = Vec::new();
            for (i, comp) in Component::all().iter().enumerate() {
                if comp.is_privileged() && !sws[i].is_active() {
                    match comp {
                        Component::Apt => batch_actions.push("apt:on"),
                        Component::Snap => batch_actions.push("snap:on"),
                        _ => {}
                    }
                }
            }

            let switches_rc = switches_rc.clone();
            let update_status = update_status.clone();
            let handler_cells = handler_cells.clone();
            let i18n_rc = i18n_rc.clone();
            let window = window.clone();
            let config = config.clone();

            glib::spawn_future_local(async move {
                let mut batch_ok = batch_actions.is_empty();
                if !batch_actions.is_empty() {
                    loop {
                        match proxy::batch_privileged(&config, &batch_actions) {
                            Ok(()) => { batch_ok = true; break; }
                            Err(e) => {
                                eprintln!("Batch enable failed: {}", e);
                                let dialog = gtk::MessageDialog::builder()
                                    .modal(true)
                                    .message_type(gtk::MessageType::Error)
                                    .text(i18n_rc.err_enable_fmt(i18n_rc.batch_comp_label(), &e))
                                    .transient_for(&window)
                                    .build();
                                dialog.add_button(i18n_rc.btn_cancel(), gtk::ResponseType::Cancel);
                                dialog.add_button(i18n_rc.btn_retry(), gtk::ResponseType::Ok);
                                let resp = dialog.run_future().await;
                                dialog.close();
                                if resp != gtk::ResponseType::Ok {
                                    break;
                                }
                            }
                        }
                    }
                }

                if batch_ok {
                    proxy::snap::mark_state(true);
                }

                let sws = switches_rc.borrow();
                let cells = handler_cells.borrow();
                for (i, cell) in cells.iter().enumerate() {
                    if let Some(ref hid) = *cell.borrow() {
                        sws[i].block_signal(hid);
                    }
                }
                for (i, comp) in Component::all().iter().enumerate() {
                    let enabled = comp.is_enabled();
                    sws[i].set_state(enabled);
                    sws[i].set_active(enabled);
                }
                for (i, cell) in cells.iter().enumerate() {
                    if let Some(ref hid) = *cell.borrow() {
                        sws[i].unblock_signal(hid);
                    }
                }
                drop(cells);
                drop(sws);
                update_status();
            });
        });
    }

    {
        let switches_rc = switches_rc.clone();
        let update_status = update_status.clone();
        let build_config = build_config.clone();
        let i18n_rc = i18n_rc.clone();
        let handler_cells = handler_cells.clone();
        let window = window.clone();

        btn_all_off.connect_clicked(move |_| {
            let config = build_config();
            let sws = switches_rc.borrow();

            for (i, comp) in Component::all().iter().enumerate() {
                if !comp.is_privileged() && sws[i].is_active() {
                    let _ = comp.disable(&config);
                }
            }

            let mut batch_actions: Vec<&str> = Vec::new();
            for (i, comp) in Component::all().iter().enumerate() {
                if comp.is_privileged() && sws[i].is_active() {
                    match comp {
                        Component::Apt => batch_actions.push("apt:off"),
                        Component::Snap => batch_actions.push("snap:off"),
                        _ => {}
                    }
                }
            }

            let switches_rc = switches_rc.clone();
            let update_status = update_status.clone();
            let handler_cells = handler_cells.clone();
            let i18n_rc = i18n_rc.clone();
            let window = window.clone();
            let config = config.clone();

            glib::spawn_future_local(async move {
                let mut batch_ok = batch_actions.is_empty();
                if !batch_actions.is_empty() {
                    loop {
                        match proxy::batch_privileged(&config, &batch_actions) {
                            Ok(()) => { batch_ok = true; break; }
                            Err(e) => {
                                eprintln!("Batch disable failed: {}", e);
                                let dialog = gtk::MessageDialog::builder()
                                    .modal(true)
                                    .message_type(gtk::MessageType::Error)
                                    .text(i18n_rc.err_disable_fmt(i18n_rc.batch_comp_label(), &e))
                                    .transient_for(&window)
                                    .build();
                                dialog.add_button(i18n_rc.btn_cancel(), gtk::ResponseType::Cancel);
                                dialog.add_button(i18n_rc.btn_retry(), gtk::ResponseType::Ok);
                                let resp = dialog.run_future().await;
                                dialog.close();
                                if resp != gtk::ResponseType::Ok {
                                    break;
                                }
                            }
                        }
                    }
                }

                if batch_ok {
                    proxy::snap::mark_state(false);
                }

                let sws = switches_rc.borrow();
                let cells = handler_cells.borrow();
                for (i, cell) in cells.iter().enumerate() {
                    if let Some(ref hid) = *cell.borrow() {
                        sws[i].block_signal(hid);
                    }
                }
                for (i, comp) in Component::all().iter().enumerate() {
                    let enabled = comp.is_enabled();
                    sws[i].set_state(enabled);
                    sws[i].set_active(enabled);
                }
                for (i, cell) in cells.iter().enumerate() {
                    if let Some(ref hid) = *cell.borrow() {
                        sws[i].unblock_signal(hid);
                    }
                }
                drop(cells);
                drop(sws);
                update_status();
            });
        });
    }

    window.present();
}

fn main() {
    let i18n = Strings::detect();

    let app = gtk::Application::new(Some("com.proxy-bridge-manager"), Default::default());
    app.connect_activate(move |app| {
        build_ui(app, i18n);
    });
    app.run();
}
