use std::{cmp, path::Path};

use adw::{prelude::{ActionRowExt, AdwDialogExt, AlertDialogExt}, subclass::prelude::*, ActionRow};
use common_modloader::{mod_logic::mod_entry::ModEntry, settings, Launcher};
use gtk::{Align, CheckButton, gio::{self, prelude::{ApplicationExt, ListModelExt, ListModelExtManual}}, glib::{self, Object, clone, object::Cast}, prelude::{ActionMapExtManual, CheckButtonExt, GtkWindowExt, ListBoxRowExt, TextViewExt, WidgetExt}};
use crate::{buffer_formatter, installation, mod_attribution_dialog::ModAttributionWindow, models::g_mod_entry::GModEntry, settings_dialog::SettingsWindow};
use std::cell::RefCell;
use std::fs;
use rand::rng;
use rand::seq::SliceRandom;

enum Offset {
    Top,
    Up,
    Down,
    Bottom,
}

mod imp {
    use super::*;

    #[derive(Debug, Default, gtk::CompositeTemplate)]
    #[template(resource = "/Sonic4ModLoader/Sonic4ModManager/window.ui")]
    pub struct Sonic4ModManagerWindow {
        #[template_child]
        pub mod_list: TemplateChild<gtk::ListBox>,
        #[template_child]
        pub banana_container: TemplateChild<gtk::Box>,
        #[template_child]
        pub gamebanana_game_homepage: TemplateChild<gtk::Label>,
        #[template_child]
        pub no_mods_description: TemplateChild<gtk::Label>,
        #[template_child]
        pub description: TemplateChild<gtk::TextView>,
        #[template_child]
        pub refresh_button: TemplateChild<gtk::Button>,
        
        #[template_child]
        pub mod_store: TemplateChild<gio::ListStore>,
        pub selected_mod_index: RefCell<Option<String>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Sonic4ModManagerWindow {
        const NAME: &'static str = "Sonic4ModManager";
        type Type = super::Sonic4ModManagerWindow;
        type ParentType = gtk::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for Sonic4ModManagerWindow {
        fn constructed(&self) {
            self.parent_constructed();
            self.obj().setup_actions();
            self.obj().startup();
        }
    }

    impl WidgetImpl for Sonic4ModManagerWindow {}
    impl WindowImpl for Sonic4ModManagerWindow {}
    impl ApplicationWindowImpl for Sonic4ModManagerWindow {}
    impl AdwApplicationWindowImpl for Sonic4ModManagerWindow {}
}

glib::wrapper! {
    pub struct Sonic4ModManagerWindow(ObjectSubclass<imp::Sonic4ModManagerWindow>)
        @extends gtk::Widget, gtk::Window, gtk::ApplicationWindow, adw::ApplicationWindow,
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

impl Sonic4ModManagerWindow {
    pub fn new<P: glib::prelude::IsA<gtk::Application>>(application: &P) -> Self {
        glib::Object::builder()
            .property("application", application)
            .build()
    }

    fn save_mods(&self) {
        let mut result = Vec::<String>::new();
        let mod_entries = self.imp().mod_store.iter::<Object>();
        for mod_entry in mod_entries {
            let g_mod_entry = mod_entry.expect("ListModelMutatedDuringIter error in save mods")
                .downcast::<GModEntry>()
                .expect("The object should be of type `GModEntry`.");
            if g_mod_entry.enabled() {
                result.push(g_mod_entry.path());
            }
        }
        result.reverse();
        self.save_mods_ini(result);
    }

    fn save_mods_ini(&self, mods: Vec<String>) {
        match fs::create_dir_all("mods") {
            Ok(_) => println!("Created [mods] directory"),
            Err(e) => eprintln!("Coudn't create directories, they probably already exist {e}"),
        };
        match fs::write("mods/mods.ini", mods.join("\n")) {
            Ok(_) => println!("Saved mods/mods.ini"),
            Err(e) => eprintln!("Coudn't save mods/mods.ini: {e}"),
        }
    }

    fn save_mods_and_play(&self) {
        self.save_mods();
        let game_lauched = common_modloader::Launcher::launch_current_game();
        match game_lauched {
            Ok(_) => if let Some(application) = self.application() {
                application.quit();
            },
            Err(e) => eprintln!("{e}"),
        }
    }

    fn get_selected_mod_index(&self) -> Option<u32> {
        self.imp().mod_list.selected_row().map(|row| row.index() as u32)
    }

    fn move_selected_mod(&self, offset: Offset) {
        if let Some(index) = self.get_selected_mod_index() {
            let mod_to_move = self.imp().mod_store.get().item(index);
            if let Some(mod_to_move) = mod_to_move {
                self.imp().mod_store.remove(index);
                let final_index = match offset {
                    Offset::Top => 0,
                    Offset::Up => match index {0 => 0, _ => index - 1},
                    Offset::Down => cmp::min(index + 1, self.imp().mod_store.n_items()),
                    Offset::Bottom => self.imp().mod_store.n_items(),
                };

                let mod_folder = mod_to_move.downcast_ref::<GModEntry>().expect("The object should be of type `GModEntry`.").path();
                self.imp().mod_store.insert(final_index , &mod_to_move);
                self.imp().selected_mod_index.replace(Some(mod_folder));
            }
        }
    }

    fn setup_actions(&self) {
        let mod_check_action = gio::ActionEntry::builder("check_mod")
            .activate(move |app: &Self, _, _| app.imp().mod_store.remove(0))
            .build();

        let move_mod_to_top_action = gio::ActionEntry::builder("move_mod_to_top")
            .activate(move |app: &Self, _, _| app.move_selected_mod(Offset::Top))
            .build();

        let move_mod_up_action = gio::ActionEntry::builder("move_mod_up")
            .activate(move |app: &Self, _, _| app.move_selected_mod(Offset::Up))
            .build();

        let move_mod_down_action = gio::ActionEntry::builder("move_mod_down")
            .activate(move |app: &Self, _, _| app.move_selected_mod(Offset::Down))
            .build();
        
        let move_mod_to_bottom_action = gio::ActionEntry::builder("move_mod_to_bottom")
            .activate(move |app: &Self, _, _| app.move_selected_mod(Offset::Bottom))
            .build();

        let save_mods_action = gio::ActionEntry::builder("save_mods")
            .activate(move |app: &Self, _, _| app.save_mods())
            .build();

        let save_mods_and_play_action = gio::ActionEntry::builder("save_mods_and_play")
            .activate(move |app: &Self, _, _| app.save_mods_and_play())
            .build();

        let open_mods_folder_action = gio::ActionEntry::builder("open_mods_folder")
            .activate(move |app: &Self, _, _| app.open_mods_folder())
            .build();

        let refresh_mod_list_action = gio::ActionEntry::builder("refresh_mod_list")
            .activate(move |app: &Self, _, _| app.refresh_mod_list())
            .build();

        let randomize_mod_list_action = gio::ActionEntry::builder("randomize_mod_list")
            .activate(move |app: &Self, _, _| app.randomize_mod_list())
            .build();

        let show_settings_action = gio::ActionEntry::builder("show_settings")
            .activate(move |app: &Self, _, _| app.show_settings())
            .build();
        
        let show_mod_attribution_action = gio::ActionEntry::builder("show_mod_attribution")
            .activate(move |app: &Self, _, _| app.show_mod_attribution())
            .build();

        self.add_action_entries([
            mod_check_action,
            move_mod_to_top_action,
            move_mod_up_action,
            move_mod_down_action,
            move_mod_to_bottom_action,
            save_mods_action,
            save_mods_and_play_action,
            open_mods_folder_action,
            refresh_mod_list_action,
            randomize_mod_list_action,
            show_settings_action,
            show_mod_attribution_action,
        ]);
    }

    fn show_settings(&self) {
        SettingsWindow::new().present();
    }

    fn create_mod_list_closure(&self, obj: &gtk::glib::Object) -> gtk::Widget {
        let g_mod_entry = obj
            .downcast_ref::<GModEntry>()
            .expect("The object should be of type `GModEntry`.");

        let check_button = CheckButton::builder()
            .valign(Align::Center)
            .active(g_mod_entry.enabled())
            .can_focus(false)
            .build();

        let g_mod_entry_ = g_mod_entry.clone();
        check_button.connect_toggled(move |check_box| g_mod_entry_.set_enabled(check_box.is_active()));

        let version_string = match g_mod_entry.version() {
            Some(version) => {
                match g_mod_entry.authors() {
                    Some(authors) => format!("Version {version} by {authors}"),
                    None => format!("Version {version}")
                }
            },
            None => match g_mod_entry.authors() {
                Some(authors) => format!("by {authors}"),
                None => "".to_string()
            },
        };

        let row = ActionRow::builder()
            .title(g_mod_entry.title().unwrap_or(g_mod_entry.path()))
            .subtitle(version_string)
            .use_markup(false)
            .build();
        row.add_prefix(&check_button);

        row.upcast::<gtk::Widget>()
    }

    fn refresh_mod_list(&self) {
        let mod_entries = ModEntry::load("./mods");
        let g_mod_entries = mod_entries.iter().map(GModEntry::from_mod_entry).collect::<Vec<_>>();
        self.imp().mod_store.remove_all();
        self.imp().mod_store.extend_from_slice(&g_mod_entries);
        self.imp().banana_container.set_visible(self.imp().mod_store.n_items() == 0);
    }

    fn open_mods_folder(&self) {
        match fs::create_dir_all("mods") {
            Ok(_) => println!("Created [mods] directory"),
            Err(e) => eprintln!("Coudn't create directories, they probably already exist {e}"),
        };
        match Launcher::open_mods_folder() {
            Ok(mut child) => {
                println!("Opening mods directory...");
                child.wait().expect("Explorer should have been closed successfully");
            }
            Err(e) => eprintln!("Coudn't open [mods] directory {e}"),
        };
    }

    fn randomize_mod_list(&self) {
        let range = 0..self.imp().mod_store.n_items();
        let mut result: Vec<glib::Object> = range.map(|position| self.imp().mod_store.item(position)
            .expect("I'm a teapot, the tea didn't brew that well..."))
            .collect();
        result.shuffle(&mut rng());
        result.iter().for_each(|obj| {
            let new_mod = obj
                .downcast_ref::<GModEntry>()
                .expect("The object should be of type `GModEntry`.");

            new_mod.set_enabled(rand::random_bool(0.5));
        });
        self.imp().mod_store.remove_all();
        self.imp().mod_store.extend_from_slice(&result);
    }

    fn show_mod_attribution(&self) {
        ModAttributionWindow::new().present();
    }

    fn show_first_time_dialog(&self) {
        let alert = adw::AlertDialog::new(
            Some("First Launch Dialog"),
            Some("Hello!
It seems that you have launched the Mod Manager for the first time. Do you want to install the Mod Loader to be able to launch it from other shortcuts (e.g. Steam)?

You can install/uninstall and configure it through the settings menu at any time.")
        );

        alert.add_response("no", "No");
        alert.set_response_appearance("no", adw::ResponseAppearance::Destructive);
        alert.add_response("ask_later", "Ask Later");
        alert.set_response_appearance("ask_later", adw::ResponseAppearance::Default);
        alert.add_response("yes", "Yes");
        alert.set_response_appearance("yes", adw::ResponseAppearance::Suggested);
        alert.set_close_response("ask_later");
        alert.present(Some(self));

        alert.connect_response(None, move |_, response| {
            match response {
                "no" => settings::mod_manager::save(),
                "yes" => installation::install(),
                _ => {}
            }
        });
    }

    fn load_description_of_a_mod(&self, listbox_row: Option<&gtk::ListBoxRow>) {
        match listbox_row {
            None => (),
            Some(listbox_row) => {
                let index = listbox_row.index();
                let g_mod_entry = self.imp().mod_store.item(index as u32)
                    .unwrap_or_else(|| panic!("{}", format!("Object was expected at index {index}").into_boxed_str()));
                let g_mod_entry = g_mod_entry.downcast_ref::<GModEntry>()
                    .expect("The object should be of type `GModEntry`.");
                let description = match g_mod_entry.description() {
                    None => "No description.".to_string(),
                    Some(description) => {
                        if description.starts_with("file=") {
                            let description_file = description.replacen("file=", "", 1);
                            let description_file = Path::new("mods").join(g_mod_entry.path()).join(&description_file);
                            fs::read_to_string(&description_file)
                                .unwrap_or(format!("Description file {:?} not found.", &description_file).to_string())
                        } else {
                            description
                        }
                    },
                };

                let description = buffer_formatter::format_buffer(description);
                self.imp().description.set_buffer(Some(&description));
            }
        };
    }

    fn startup(&self) {
        let game = common_modloader::Launcher::where_in_the_world_am_i();

        let gamebanana_game_homepage = match game {
            common_modloader::Game::Episode1 => "https://gamebanana.com/games/6595",
            common_modloader::Game::Episode2 => "https://gamebanana.com/games/6597",
            _ => "https://gamebanana.com/tools/6546",
        };

        self.imp().gamebanana_game_homepage.set_markup(
            format!("<a href=\"{}\">Visit GameBanana to download mods</a>", gamebanana_game_homepage).as_str()
        );

        self.imp().no_mods_description.set_markup(
            "Click \"Open in Explorer\" to reveal the mods folder.
Here are some resources to start modding:
<a href=\"https://github.com/OSA413/Sonic4_Tools\">🧮 Sonic 4 Tools Repository 🛠️</a>
<a href=\"https://gamebanana.com/tuts/14585\">📖 \"Modding as for its current state\" guide 🤝</a>
Happy modding!"
        );

        let closure = {
            clone!(
                #[strong (rename_to = this)] self,
                move |obj: &glib::Object| this.create_mod_list_closure(obj)
            )
        };
        self.imp().mod_list.bind_model(Some(&self.imp().mod_store.get()), move |obj: &glib::Object| closure(obj));

        let closure = {
            clone!(
                #[strong (rename_to = this)] self,
                move |listbox_row: Option<&gtk::ListBoxRow>| this.load_description_of_a_mod(listbox_row)
            )
        };

        self.imp().mod_list.connect_row_selected(move |_, listbox_row| closure(listbox_row));

        self.imp().refresh_button.grab_focus();

        self.refresh_mod_list();

        let description = fs::read_to_string("Mod Loader - Whats new.txt").unwrap_or("File \"Mod Loader - Whats new.txt\" not found.".to_string());
        let description = format!("Select a mod to read its description\n\n[c][b][i]What's new:[\\i][\\b]\n{description}\n\nHome page: https://github.com/OSA413/Sonic4_ModLoader");
        let description = buffer_formatter::format_buffer(description);
        self.imp().description.set_buffer(Some(&description));
        
        common_gtk4::show_admin_warning(self);

        if let installation::InstallationStatus::FirstLaunch = installation::get_installation_status() {
            self.show_first_time_dialog();
        }
    }
}
