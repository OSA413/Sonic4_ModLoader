use adw::subclass::prelude::*;
use common_modloader::mod_logic::mod_entry::ModEntry;
use gtk::{gio::{self, prelude::ActionMapExtManual}, glib, prelude::{GtkWindowExt, TextViewExt}};

mod imp {
    use super::*;

    #[derive(Debug, Default, gtk::CompositeTemplate)]
    #[template(resource = "/Sonic4ModLoader/Sonic4ModManager/window_mod_attribution.ui")]
    pub struct ModAttributionWindow {
        #[template_child]
        pub mod_attribution_list: TemplateChild<gtk::TextView>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ModAttributionWindow {
        const NAME: &'static str = "ModAttribution";
        type Type = super::ModAttributionWindow;
        type ParentType = gtk::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for ModAttributionWindow {
        fn constructed(&self) {
            self.parent_constructed();
            self.obj().setup_actions();
            self.obj().startup();
        }
    }

    impl WidgetImpl for ModAttributionWindow {}
    impl WindowImpl for ModAttributionWindow {}
    impl ApplicationWindowImpl for ModAttributionWindow {}
    impl AdwApplicationWindowImpl for ModAttributionWindow {}
}

glib::wrapper! {
    pub struct ModAttributionWindow(ObjectSubclass<imp::ModAttributionWindow>)
        @extends gtk::Widget, gtk::Window, adw::Window, gtk::ApplicationWindow, adw::ApplicationWindow,
        @implements
            gio::ActionGroup,
            gio::ActionMap,
            gtk::ConstraintTarget,
            gtk::Buildable,
            gtk::Accessible,
            gtk::ShortcutManager,
            gtk::Root,
            gtk::Native;
}

impl Default for ModAttributionWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl ModAttributionWindow {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }

    fn startup(&self) {
        self.load_mod_list();
    }

    fn copy_to_clipboard(&self) {
        self.imp().mod_attribution_list.emit_select_all(true);
        self.imp().mod_attribution_list.emit_copy_clipboard();
    }

    fn load_mod_list(&self) {
        let buffer_builder = gtk::TextBuffer::builder();
        let mut attribution_text = "".to_string();
        let mods = ModEntry::load("mods");

        for mmod in mods {
            if !mmod.enabled {
                continue;
            }
            let real_title_of_the_mod = mmod.title.unwrap_or(mmod.path);
            attribution_text.push_str("* ");
            attribution_text.push_str(&real_title_of_the_mod.into_boxed_str());
            mmod.authors.map(|authors| attribution_text.push_str(&format!(" by {}", authors).into_boxed_str()));
            attribution_text.push_str("\n");
        }
        if attribution_text.is_empty() {
            attribution_text.push_str("No mods enabled.");
        }
        let buffer_builder = buffer_builder.text(attribution_text);
        self.imp().mod_attribution_list.set_buffer(Some(&buffer_builder.build()));
    }

    fn setup_actions(&self) {
        let close_action = gio::ActionEntry::builder("close")
            .activate(move |app: &Self, _, _| {app.close();})
            .build();

        let copy_action = gio::ActionEntry::builder("copy")
            .activate(move |app: &Self, _, _| {app.copy_to_clipboard();})
            .build();

        self.add_action_entries([
            close_action,
            copy_action,
        ]);
    }
}
