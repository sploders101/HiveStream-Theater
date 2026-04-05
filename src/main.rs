use gtk::glib;
use gtk::prelude::*;

use crate::components::navgrid::new_navgrid;
use crate::components::navgrid::NavItem;

pub mod components;

const APP_ID: &str = "com.shaunkeys.HiveStreamTheater";

// Include the CSS file at compile time using include_str!
const CSS: &str = include_str!("../assets/style.css");

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &gtk::Application) {
    // Load the embedded CSS
    let provider = gtk::CssProvider::new();
    provider.load_from_string(CSS);

    // Add the CSS provider to the default screen
    let display = gtk::gdk::Display::default().expect("Error getting default display");
    gtk::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let screen_stack = gtk::Stack::builder()
        .focusable(true)
        .transition_type(gtk::StackTransitionType::Crossfade)
        .transition_duration(300)
        .build();

    let homescreen = build_homescreen();
    screen_stack.add_child(&homescreen);

    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("HiveStream Theater")
        .fullscreened(false)
        .child(&screen_stack)
        .build();
    window.present();
}

fn build_homescreen() -> impl IsA<gtk::Widget> {
    let homescreen = new_navgrid(vec![
        NavItem {
            name: String::from("Netflix"),
            icon: String::from("./assets/tiles/netflix.jpg"),
        },
        NavItem {
            name: String::from("Testing 1"),
            icon: String::from("./assets/tiles/tile-01.jpg"),
        },
        NavItem {
            name: String::from("Testing 2"),
            icon: String::from("./assets/tiles/tile-02.jpg"),
        },
        NavItem {
            name: String::from("Testing 3"),
            icon: String::from("./assets/tiles/tile-03.jpg"),
        },
        NavItem {
            name: String::from("Testing 4"),
            icon: String::from("./assets/tiles/tile-04.jpg"),
        },
        NavItem {
            name: String::from("Testing 5"),
            icon: String::from("./assets/tiles/tile-01.jpg"),
        },
        NavItem {
            name: String::from("Testing 6"),
            icon: String::from("./assets/tiles/tile-02.jpg"),
        },
        NavItem {
            name: String::from("Testing 7"),
            icon: String::from("./assets/tiles/tile-03.jpg"),
        },
        NavItem {
            name: String::from("Testing 8"),
            icon: String::from("./assets/tiles/tile-04.jpg"),
        },
        NavItem {
            name: String::from("Testing 9"),
            icon: String::from("./assets/tiles/tile-01.jpg"),
        },
        NavItem {
            name: String::from("Testing 10"),
            icon: String::from("./assets/tiles/tile-02.jpg"),
        },
        NavItem {
            name: String::from("Testing 11"),
            icon: String::from("./assets/tiles/tile-03.jpg"),
        },
        NavItem {
            name: String::from("Testing 12"),
            icon: String::from("./assets/tiles/tile-04.jpg"),
        },
        NavItem {
            name: String::from("Testing 13"),
            icon: String::from("./assets/tiles/tile-01.jpg"),
        },
        NavItem {
           name: String::from("Testing 14"),
            icon: String::from("./assets/tiles/tile-02.jpg"),
        },
        NavItem {
            name: String::from("Testing 15"),
            icon: String::from("./assets/tiles/tile-03.jpg"),
        },
        NavItem {
            name: String::from("Testing 16"),
            icon: String::from("./assets/tiles/tile-04.jpg"),
        },
    ]);


    return homescreen;
}
