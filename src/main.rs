use std::collections::HashMap;
use std::sync::Arc;
use std::sync::RwLock;

use gtk::glib;
use gtk::prelude::*;

use crate::components::navgrid::NavItem;
use crate::components::navgrid::new_navgrid;

pub mod backend;
pub mod components;

const APP_ID: &str = "com.shaunkeys.HiveStream";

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

    let app_controller = AppController::new(&screen_stack);

    let homescreen = build_homescreen(app_controller);
    screen_stack.add_child(&homescreen);

    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("HiveStream Theater")
        .fullscreened(false)
        .child(&screen_stack)
        .build();

    window.present();
}

struct AppController {
    stack: gtk::Stack,
    apps: RwLock<HashMap<Arc<str>, Box<dyn Application>>>,
}
impl AppController {
    pub fn new(stack: &gtk::Stack) -> Arc<Self> {
        return Arc::new(Self {
            stack: stack.clone(),
            apps: RwLock::new(HashMap::new()),
        });
    }
    pub fn register_app(&self, app: impl Application) {}
    pub fn launch_app(app_id: &str) {}
}

pub trait Application {
    fn id(&self) -> &str;
    fn id_owned(&self) -> Arc<str>;
    fn build(&self) -> gtk::Widget;
}

fn build_homescreen(app_controller: Arc<AppController>) -> impl IsA<gtk::Widget> {
    let homescreen = new_navgrid(vec![
        NavItem {
            name: String::from("Netflix"),
            app_id: String::from("com.netflix.app"),
            icon: String::from("./assets/tiles/netflix.jpg"),
        },
        NavItem {
            name: String::from("Testing 1"),
            app_id: String::from("com.example.app1"),
            icon: String::from("./assets/tiles/tile-01.jpg"),
        },
        NavItem {
            name: String::from("Testing 2"),
            app_id: String::from("com.example.app2"),
            icon: String::from("./assets/tiles/tile-02.jpg"),
        },
        NavItem {
            name: String::from("Testing 3"),
            app_id: String::from("com.example.app3"),
            icon: String::from("./assets/tiles/tile-03.jpg"),
        },
        NavItem {
            name: String::from("Testing 4"),
            app_id: String::from("com.example.app4"),
            icon: String::from("./assets/tiles/tile-04.jpg"),
        },
        NavItem {
            name: String::from("Testing 5"),
            app_id: String::from("com.example.app5"),
            icon: String::from("./assets/tiles/tile-01.jpg"),
        },
        NavItem {
            name: String::from("Testing 6"),
            app_id: String::from("com.example.app6"),
            icon: String::from("./assets/tiles/tile-02.jpg"),
        },
        NavItem {
            name: String::from("Testing 7"),
            app_id: String::from("com.example.app7"),
            icon: String::from("./assets/tiles/tile-03.jpg"),
        },
        NavItem {
            name: String::from("Testing 8"),
            app_id: String::from("com.example.app8"),
            icon: String::from("./assets/tiles/tile-04.jpg"),
        },
        NavItem {
            name: String::from("Testing 9"),
            app_id: String::from("com.example.app9"),
            icon: String::from("./assets/tiles/tile-01.jpg"),
        },
        NavItem {
            name: String::from("Testing 10"),
            app_id: String::from("com.example.app10"),
            icon: String::from("./assets/tiles/tile-02.jpg"),
        },
        NavItem {
            name: String::from("Testing 11"),
            app_id: String::from("com.example.app11"),
            icon: String::from("./assets/tiles/tile-03.jpg"),
        },
        NavItem {
            name: String::from("Testing 12"),
            app_id: String::from("com.example.app12"),
            icon: String::from("./assets/tiles/tile-04.jpg"),
        },
        NavItem {
            name: String::from("Testing 13"),
            app_id: String::from("com.example.app13"),
            icon: String::from("./assets/tiles/tile-01.jpg"),
        },
        NavItem {
            name: String::from("Testing 14"),
            app_id: String::from("com.example.app14"),
            icon: String::from("./assets/tiles/tile-02.jpg"),
        },
        NavItem {
            name: String::from("Testing 15"),
            app_id: String::from("com.example.app15"),
            icon: String::from("./assets/tiles/tile-03.jpg"),
        },
        NavItem {
            name: String::from("Testing 16"),
            app_id: String::from("com.example.app16"),
            icon: String::from("./assets/tiles/tile-04.jpg"),
        },
    ]);

    return homescreen;
}
