use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use std::cell::RefCell;

mod imp {
    use super::*;

    #[derive(Default, glib::Properties)]
    #[properties(wrapper_type = super::GridTile)]
    pub struct GridTile {
        pub child: RefCell<Option<gtk::Widget>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for GridTile {
        const NAME: &'static str = "GridTile";
        type Type = super::GridTile;
        type ParentType = gtk::Button;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("grid-tile");
        }
    }

    impl ObjectImpl for GridTile {}

    impl ButtonImpl for GridTile {}
    impl WidgetImpl for GridTile {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            match orientation {
                gtk::Orientation::Horizontal => {
                    // Let parent decide width
                    (0, -1, -1, -1)
                }
                gtk::Orientation::Vertical => {
                    if for_size > 0 {
                        let h = for_size * 9 / 16;
                        (h, h, -1, -1)
                    } else {
                        (0, -1, -1, -1)
                    }
                }
                _ => (0, -1, -1, -1),
            }
        }

        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            if let Some(child) = self.child.borrow().as_ref() {
                child.allocate(width, height, baseline, None);
            }

            // Always chain up
            self.parent_size_allocate(width, height, baseline);
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let obj = self.obj();
            let width = obj.width() as f32;
            let height = obj.height() as f32;

            let rect = gtk::graphene::Rect::new(0.0, 0.0, width, height);

            let radius = 7.0;

            let rounded = gtk::gsk::RoundedRect::from_rect(rect, radius);

            snapshot.push_rounded_clip(&rounded);

            if let Some(child) = self.child.borrow().as_ref() {
                obj.snapshot_child(child, snapshot);
            }

            snapshot.pop();
        }
    }
}

glib::wrapper! {
    pub struct GridTile(ObjectSubclass<imp::GridTile>)
        @extends gtk::Button, gtk::Widget,
        @implements gtk::Actionable, gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl GridTile {
    pub fn new() -> Self {
        let obj: Self = glib::Object::new();
        obj.set_hexpand(true);
        obj.set_vexpand(false);
        obj.set_layout_manager(None::<gtk::LayoutManager>);
        obj
    }

    pub fn set_child(&self, child: Option<&impl IsA<gtk::Widget>>) {
        let imp = self.imp();

        // Remove old child
        if let Some(old) = imp.child.borrow_mut().take() {
            old.unparent();
        }

        // Add new child
        if let Some(child) = child {
            let child = child.clone().upcast::<gtk::Widget>();
            child.set_parent(self);
            imp.child.replace(Some(child));
        }
    }
}
