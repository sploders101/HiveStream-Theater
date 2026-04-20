use std::{cell::Ref, rc::Rc};

use gtk::{gio::ListStore, glib::BoxedAnyObject, prelude::ListItemExt, prelude::*};

use crate::components::grid_tile::GridTile;

pub fn new_navgrid(items: Vec<NavItem>) -> gtk::GridView {
    let items: Vec<Rc<NavItem>> = items.into_iter().map(Rc::new).collect();
    let model = ListStore::new::<BoxedAnyObject>();
    for item in items {
        model.append(&BoxedAnyObject::new(item));
    }
    let selection = gtk::SingleSelection::new(Some(model));

    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, item| {
        let container = GridTile::new();
        item.downcast_ref::<gtk::ListItem>()
            .expect("Invalid item downcast")
            .set_child(Some(&container));
    });
    factory.connect_bind(|_, item| {
        let item = item.downcast_ref::<gtk::ListItem>().unwrap();

        let obj = item.child().expect("List item missing");
        let obj = obj.downcast_ref::<GridTile>().expect("Invalid list item");

        let data = match item.item().and_downcast::<BoxedAnyObject>() {
            Some(data) => data,
            None => return,
        };
        let data: Ref<Rc<NavItem>> = data.borrow();
        let data_rc: Rc<NavItem> = data.clone();
        drop(data);

        obj.connect_activate(glib::clone!(
            #[weak] data_rc,
            move |_tile| {
                println!("{} clicked!", data_rc.name);
            },
        ));

        let picture = gtk::Picture::for_filename(&data_rc.icon);
        picture.set_content_fit(gtk::ContentFit::Cover);
        obj.set_child(Some(&picture));
    });

    let grid = gtk::GridView::builder()
        .hexpand_set(true)
        .vexpand_set(true)
        .min_columns(5)
        .max_columns(5)
        .orientation(gtk::Orientation::Vertical)
        .css_classes(vec!["home-grid"])
        .model(&selection)
        .factory(&factory)
        .build();

    return grid;
}

pub struct NavItem {
    pub name: String,
    pub app_id: String,
    pub icon: String,
}
