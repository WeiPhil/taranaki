use super::RecFilterInterface;
use crate::{
    base::{Float, ScalarFloat},
    gen_struct_config,
};
use std::fmt::Debug;

/**
 *  This implements the simplest possible reconstruction filter : a mean filter, aka box filter.
 *  It usually gives very poor results as it occupies infinite bandwith in the frequency domain.
 *  It can thus create significant aliasing and banding issues.
 *  However it can serve as a good baseline for comparing with other filters and
 *  is computationally very efficient when limiting it's radius to a pixel (i.e radius = 0.5).
 */
#[derive(Clone)]
pub struct Mean {
    radius: Float,
}

gen_struct_config!(MeanConfig for Mean, {
    radius: Float = Float::from(0.5)
});

impl From<MeanConfig> for Mean {
    /// Constructs a box filter with the given radius (in pixels)
    fn from(config: MeanConfig) -> Self {
        Mean {
            radius: config.radius,
        }
    }
}

impl RecFilterInterface for Mean {
    /// Evaluate the mean filter (box filter). Every sample is equally weighted.
    #[inline(always)]
    fn eval(&self, _d: Float) -> Float {
        Float::from(1.0)
    }

    /// Returns the radius of the filter
    #[inline(always)]
    fn radius(&self) -> Float {
        self.radius
    }
}

impl Debug for Mean {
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

    impl UpdateWith<MeanConfig> for Mean {}

    impl ConfigurableUi for MeanConfig {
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
            });
            update_parent
        }
    }
}
