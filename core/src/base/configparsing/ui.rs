use std::{collections::HashMap, path::PathBuf};

use crate::{base::filemanager::FileManager, scene::SceneEdit};

use super::{Configurable, TnkiConfigId};

/// A trait that can be implemented to provide a configurable user interface when a gui is used
pub trait ConfigurableUi {
    /// Updates the ui and the passed scene file if the configuration changed.
    /// If the return value is true the caller needs to update the scene because of the change
    /// This is helpfull when the caller has control over the underlying data, e.g. a BsdfInterface
    fn configurable_ui(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
    ) -> bool;
}

/// A trait that can be implemented to provide a better
pub trait UpdateWith<T: Into<Self> + Configurable>
where
    Self: Sized,
{
    fn update_with(&mut self, config: T) {
        *self = config.into()
    }
}

pub fn configure_filename(
    ui: &mut egui::Ui,
    filename: &mut PathBuf,
    browse_file: &dyn Fn() -> Option<PathBuf>,
) -> Option<PathBuf> {
    let mut filename_str = filename.display().to_string();

    let mut changed_filename = None;
    ui.horizontal(|ui| {
        if ui.button(" 🗁 Open ").clicked() {
            if let Some(new_filename) = browse_file() {
                if FileManager::exists(&new_filename) {
                    changed_filename = Some(new_filename);
                }
            }
        }

        let response = ui.text_edit_singleline(&mut filename_str);

        *filename = PathBuf::from(filename_str);
        if response.lost_focus() {
            if FileManager::exists(&filename) {
                changed_filename = Some(filename.clone());
            }
        }
    });

    changed_filename
}

/// Opens a file dialog to choose an Wavefront .obj file and returns the complete path
pub fn browse_obj_file() -> Option<PathBuf> {
    let file_dialog = rfd::FileDialog::new()
        .set_directory(&std::env::current_dir().unwrap())
        .add_filter("Wavefront .obj file", &["obj"])
        .pick_file();

    if let Some(filename) = file_dialog {
        Some(filename)
    } else {
        None
    }
}

/// Opens a file dialog to choose a bitmap file and returns the complete path
pub fn browse_bitmap_file() -> Option<PathBuf> {
    let file_dialog = rfd::FileDialog::new()
        .set_directory(&std::env::current_dir().unwrap())
        .add_filter("hdr image", &["exr", "hdr"])
        .add_filter("ldr image", &["png", "tiff", "jpg", "gif"])
        .pick_file();

    if let Some(filename) = file_dialog {
        Some(filename)
    } else {
        None
    }
}

/// A helper function to handle responses in the ui. It sets the update_parent to true
/// if the widget was either dragged or we lost focus (finished typing, clicked somewhere else)
#[inline(always)]
pub fn update_on_drag_or_lost_focus(response: egui::Response, should_update: &mut bool) {
    if (response.dragged() && response.changed()) || response.lost_focus() {
        *should_update = true;
    }
}

#[macro_export]
macro_rules! selectable_enum_config_types {
    ($ui:ident,$replace_opt:ident,$enumtype:ident,[$($variant:ident),+ $(,)?]) => {
        $($ui.selectable_value(&mut $replace_opt, Some($enumtype::$variant), $enumtype::$variant.to_string());)+
    };
}

#[macro_export]
macro_rules! enum_config_configurable_uis {
    ($self:ident,$ui:ident,$ctx:ident,$scene_edits:ident, $update_var:ident, $enumconfig:ident, $enumtype:ident,[$($variant:ident),+ $(,)?]) => {
        #[allow(unreachable_patterns)]
        match $self {
            $($enumconfig::$variant(config) => {
                if config.configurable_ui($ui, $ctx, $scene_edits) {
                    $update_var = true;
                }
            }),+
            _ => ()
        }
    };
}

#[macro_export]
macro_rules! enum_config_collapsing_header_configurable_uis {
    ($self:ident,$ui:ident, $ctx:ident, $scene_edits:ident, $update_var:ident, $enumconfig:ident, $enumtype:ident,[$($variant:ident),+ $(,)?]) => {
        #[allow(unreachable_patterns)]
        match $self {
            $($enumconfig::$variant(config) => {
                egui::CollapsingHeader::new($enumtype::$variant.to_string())
                    .default_open(true)
                    .id_source(config.id())
                    .show($ui, |ui| {
                        if config.configurable_ui(ui, $ctx, $scene_edits) {
                            $update_var = true;
                        }
                    });
            }),+
            _ => ()
        }
    };
}
