use super::BsdfInterface;

use crate::{
    base::{
        configparsing::{Configurable, TnkiConfigId},
        records::{BsdfLobe, BsdfRecord, ItsRecord, Measure},
        spectrum::{SpectralPdf, Spectrum, Zero},
        Float,
    },
    gen_struct_config,
    samplers::Sampler,
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
};
use std::fmt::Debug;

/// A null BSDF which acts as noop on the incoming ray.
/// This can be usefull in some situations where boundaries have no interaction effect
#[derive(Clone)]
pub struct Null {
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(NullConfig for Null);

impl From<NullConfig> for Null {
    fn from(config: NullConfig) -> Null {
        Null {
            config_id: config.id(),
        }
    }
}

impl BsdfInterface for Null {
    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        _sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        bsdf_rec.wo = Some(-bsdf_rec.its.wi);
        bsdf_rec.sampled_lobe = BsdfLobe::NULL;
        bsdf_rec.measure = Measure::Dirac;
        bsdf_rec.eta = Float::from(1.0);
        (Spectrum::from(1.0), SpectralPdf::from(1.0))
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        if bsdf_rec.measure != Measure::Dirac {
            Spectrum::zero()
        } else {
            Spectrum::from(1.0)
        }
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> SpectralPdf {
        if bsdf_rec.measure != Measure::Dirac {
            SpectralPdf::zero()
        } else {
            SpectralPdf::from(1.0)
        }
    }

    fn lobes(&self, _its: &ItsRecord) -> BsdfLobe {
        BsdfLobe::NULL
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

impl Debug for Null {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Null []")
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::ui::{ConfigurableUi, UpdateWith},
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl UpdateWith<NullConfig> for Null {}

    impl ConfigurableUi for NullConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::Context,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            ui.label("null bsdf");
            false
        }
    }
}

test_sample_equal_eval_over_pdf!(Null, NullConfig::default(), 1000);
test_sample_and_pdf_consistent!(Null, NullConfig::default(), 1000);
