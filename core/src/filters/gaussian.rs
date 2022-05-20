use super::RecFilterInterface;
use crate::{
    base::{Float, ScalarFloat},
    gen_struct_config,
};
use std::fmt::Debug;

#[cfg(feature = "forward_autodiff")]
use crate::base::FloatTrait;

/**
 *  This implements a gaussian filter. This is a very commonly used filter as it is quite robust to aliasing.
 *  As a result of the filtering, the image gets slightly blurred and usually perceived as more pleasing.   
 */
#[derive(Clone)]
pub struct Gaussian {
    /// Radius (in pixels) of the gaussian filter
    radius: Float,
    /// Standard deviation of the gaussian
    std_dev: Float,
}

gen_struct_config!(GaussianConfig for Gaussian, {
    radius: Float = Float::from(2.0),
    std_dev: Float = Float::from(0.5)
});

impl From<GaussianConfig> for Gaussian {
    /// Constructs a gaussian filter with custom radius standard deviation 0.5
    fn from(config: GaussianConfig) -> Gaussian {
        Gaussian {
            radius: config.radius,
            std_dev: config.std_dev,
        }
    }
}

impl Gaussian {
    /// Returns the standard deviation of the filter
    pub fn std_dev(&self) -> Float {
        self.std_dev
    }
}

impl RecFilterInterface for Gaussian {
    /// Evaluate a 1d gaussian filter centered at 0
    fn eval(&self, d: Float) -> Float {
        let alpha = -1.0 / (2.0 * self.std_dev * self.std_dev);
        (alpha * d * d).exp() - (alpha * self.radius * self.radius).exp().max(0.0)
    }

    /// Returns the radius of the filter
    fn radius(&self) -> Float {
        self.radius
    }
}

impl Debug for Gaussian {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "MeanFilter [ radius = {} ]", self.radius)
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::{
            ui::{update_on_drag_or_lost_focus, ConfigurableUi, UpdateWith},
            TnkiConfigId,
        },
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl UpdateWith<GaussianConfig> for Gaussian {}

    impl ConfigurableUi for GaussianConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::Context,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical_centered_justified(|ui| {
                ui.horizontal(|ui| {
                    ui.label("radius");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.radius)
                                .clamp_range(0.0..=10.0)
                                .speed(0.5),
                        ),
                        &mut update_parent,
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("standard deviation");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.std_dev)
                                .clamp_range(0.05..=10.0)
                                .speed(0.05),
                        ),
                        &mut update_parent,
                    );
                });
            });
            update_parent
        }
    }
}
