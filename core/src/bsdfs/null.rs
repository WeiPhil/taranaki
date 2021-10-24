use super::BsdfInterface;

use crate::{
    base::records::{BsdfLobe, BsdfRecord, Measure},
    base::{
        configparsing::{Configurable, TnkiConfigId},
        spectrum::{SpectralPdf, Spectrum, Zero},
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

impl Null {
    fn new(config: NullConfig) -> Null {
        Null {
            config_id: config.id(),
        }
    }
}

impl BsdfInterface for Null {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, _sampler: &mut Sampler) -> Spectrum {
        bsdf_rec.wo = Some(-bsdf_rec.its.wi);
        bsdf_rec.sampled_lobe = BsdfLobe::NULL;
        bsdf_rec.measure = Measure::Dirac;
        bsdf_rec.eta = 1.0;
        Spectrum::from(1.0)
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

    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        _sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        bsdf_rec.wo = Some(-bsdf_rec.its.wi);
        bsdf_rec.sampled_lobe = BsdfLobe::NULL;
        (Spectrum::from(1.0), SpectralPdf::from(1.0))
    }

    fn lobes(&self) -> BsdfLobe {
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
    use crate::{base::configparsing::ui::ConfigurableUi, scene::SceneEdit};
    use std::collections::HashMap;

    impl ConfigurableUi for NullConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            ui.label("null bsdf");
            false
        }
    }
}

test_sample_equal_eval_over_pdf!(Null, NullConfig::default(), 1000);
test_sample_and_pdf_consistent!(Null, NullConfig::default(), 1000);
