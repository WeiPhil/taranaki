use super::BsdfInterface;

use crate::{
    base::records::{BsdfLobe, BsdfRecord, Measure},
    base::{
        configparsing::{Configurable, TnkiConfigId},
        frame::Frame,
        optics::reflect,
        spectrum::{Spectrum, Zero},
        Float, PI,
    },
    gen_struct_config,
    samplers::Sampler,
};

use std::fmt::Debug;
#[derive(Debug, Clone)]
pub struct Iridescent {
    /// External index of refraction
    eta_ext: Float,
    /// Index of refraction of the thin-film (real only)
    eta_film: Float,
    /// Thin-film thickness (in nanometer)
    film_thickness: Float,
    /// Index of refraction of the base layer (real part)
    eta_base: Float,
    /// Index of refraction of the base layer (imaginary part)
    kappa_base: Float,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(IridescentConfig for Iridescent, {
    eta_ext: Float where "default_eta_ext" = 1.0,
    eta_film: Float where "default_eta_film" = 1.0,
    film_thickness: Float where "default_film_thickness" = 400.0,
    eta_base: Float where "default_eta_base" = 0.0,
    kappa_base: Float where "default_kappa_base" = 1.0,
});

impl Iridescent {
    pub fn new(config: IridescentConfig) -> Iridescent {
        let config_id = config.id();
        Iridescent {
            eta_ext: config.eta_ext,
            eta_film: config.eta_film,
            film_thickness: config.film_thickness,
            eta_base: config.eta_base,
            kappa_base: config.kappa_base,
            config_id,
        }
    }
}

macro_rules! sqr {
    ($v:expr) => {
        $v * $v
    };
}

impl Iridescent {
    fn ub_vb(eta_a: Float, eta_b: Float, kappa_b: Float, cos_theta_a: Float) -> (Float, Float) {
        let sin_theta_a_sqr = 1.0 - sqr!(cos_theta_a);
        let u = sqr!(eta_b) - sqr!(kappa_b) - sqr!(eta_a) * sin_theta_a_sqr;
        let v = (sqr!(u) + 4.0 * sqr!(eta_b) * sqr!(kappa_b)).sqrt();
        let u_b = ((u + v) * 0.5).sqrt();
        let v_b = ((-u + v) * 0.5).sqrt();
        (u_b, v_b)
    }

    fn fresnel_amplitude_exact(
        eta_a: Float,
        eta_b: Float,
        kappa_b: Float,
        cos_theta_a: Float,
    ) -> (Float, Float) {
        let (u_b, v_b) = Self::ub_vb(eta_a, eta_b, kappa_b, cos_theta_a);

        let r_s_num = sqr!(eta_a * cos_theta_a - u_b) + sqr!(v_b);
        let r_s_denom = sqr!(eta_a * cos_theta_a + u_b) + sqr!(v_b);
        let r_s = r_s_num / r_s_denom;

        let c1 = (sqr!(eta_b) - sqr!(kappa_b)) * cos_theta_a;
        let c2 = eta_a * u_b;
        let c3 = 2.0 * eta_b * kappa_b * cos_theta_a;
        let c4 = eta_a * v_b;
        let r_p_num = sqr!(c1 - c2) + sqr!(c3 - c4);
        let r_p_denom = sqr!(c1 + c2) + sqr!(c3 + c4);

        let r_p = r_p_num / r_p_denom;
        (r_s, r_p)
    }

    fn fresnel_phase_exact(
        eta_a: Float,
        eta_b: Float,
        kappa_b: Float,
        cos_theta_a: Float,
    ) -> (Float, Float) {
        let (u_b, v_b) = Self::ub_vb(eta_a, eta_b, kappa_b, cos_theta_a);

        let phi_s = (2.0 * v_b * eta_a * cos_theta_a)
            .atan2(sqr!(u_b) + sqr!(v_b) - sqr!(eta_a) * sqr!(cos_theta_a));

        let phi_p_num = 2.0
            * eta_a
            * cos_theta_a
            * (2.0 * eta_b * kappa_b * u_b + (sqr!(kappa_b) - sqr!(eta_b)) * v_b);

        let phi_p_denom = sqr!(sqr!(eta_b) + sqr!(kappa_b)) * sqr!(cos_theta_a)
            - sqr!(eta_a) * (sqr!(u_b) + sqr!(v_b));

        let phi_p = phi_p_num.atan2(phi_p_denom);

        (phi_s, phi_p)
    }

    /**
     *  Computes the fresnel and the transmitted direction's cos_theta (in absolute value) for a given incident
     *  direction's cos_theta and the relative index of refraction ( assuming eta = int_ior/ext_ior ).
     *  The function will swap the eta with inv_eta if cos_theta_i > 0.
     */
    pub fn fresnel_dielectric_exact(
        cos_theta_i: Float,
        eta: Float,
        inv_eta: Float,
    ) -> (Float, Float, Float) {
        if (eta - 1.0).abs() < Float::EPSILON {
            return (cos_theta_i, 0.0, 0.0);
        }

        let mut cos_theta_i = cos_theta_i;

        let flip = cos_theta_i > 0.0;
        // Swap the relative index of refractions if we are coming from the exterior of the shape
        let factor;
        if flip {
            factor = inv_eta;
        } else {
            factor = eta;
            cos_theta_i = -cos_theta_i;
        }

        // Compute the squared sin_theta using Snell's law
        let sin_theta_sqr = sqr!(factor) * (1.0 - sqr!(cos_theta_i));

        // Total internal reflection when the square root would be undefined
        if sin_theta_sqr >= 1.0 {
            return (cos_theta_i.abs(), 1.0, 1.0);
        }
        let cos_theta_t = (1.0 - sin_theta_sqr).sqrt();

        // The reflectance for s-polarized (German - senkrecht) light
        let rs = (cos_theta_i - eta * cos_theta_t) / (cos_theta_i + eta * cos_theta_t);
        // The reflectance for p-polarized (parallel) light
        let rp = (eta * cos_theta_i - cos_theta_t) / (eta * cos_theta_i + cos_theta_t);

        (cos_theta_t, rs, rp)
    }

    fn airy_reflectance(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        // Reference model for spectral rendering

        let sample_wavelengths = {
            // For RGB we take the wavelength corresponding to the mode of each CIE XYZ sensitivity curve
            #[cfg(feature = "rgb")]
            {
                Spectrum::from_slice(&[580.0, 550.0, 450.0])
            }
            // Otherwise we use the incoming wavelength at the intersection
            #[cfg(feature = "spectral")]
            {
                Spectrum::from(&bsdf_rec.its.wavelengths)
            }
        };

        let cos_theta_1 = Frame::cos_theta(&bsdf_rec.its.wi);

        let (cos_theta_2, r_s_12, r_p_12) = Self::fresnel_dielectric_exact(
            cos_theta_1,
            self.eta_film / self.eta_ext,
            self.eta_ext / self.eta_film,
        );

        let (r_s_12, r_p_12) = (Spectrum::from(r_s_12), Spectrum::from(r_p_12));

        let (phi_12_s, phi_12_p) =
            Self::fresnel_phase_exact(self.eta_ext, self.eta_film, 0.0, cos_theta_1);

        let (phi_12_s, phi_12_p) = (Spectrum::from(phi_12_s.max(0.0)), Spectrum::from(phi_12_p.max(0.0)));

        let (r_s_12_sqr, r_p_12_sqr) = (sqr!(r_s_12), sqr!(r_p_12));

        let (r_s_12, r_p_12) = (
            r_s_12.abs() * phi_12_s.cos(),
            r_p_12.abs() * phi_12_p.cos(),
        );

        let (rho_23_s_sqr, rho_23_p_sqr) = Self::fresnel_amplitude_exact(
            self.eta_film,
            self.eta_base,
            self.kappa_base,
            cos_theta_2,
        );

        let (rho_23_s_sqr, rho_23_p_sqr) =
            (Spectrum::from(rho_23_s_sqr), Spectrum::from(rho_23_p_sqr));

        let (phi_23_s, phi_23_p) =
            Self::fresnel_phase_exact(self.eta_film, self.eta_base, self.kappa_base, cos_theta_2);

        let (phi_23_s, phi_23_p) = (Spectrum::from(phi_23_s), Spectrum::from(phi_23_p));

        let (rho_23_s, rho_23_p) = (rho_23_s_sqr.sqrt(), rho_23_p_sqr.sqrt());

        let beta =
            2.0 * PI / sample_wavelengths * self.eta_film * self.film_thickness * cos_theta_2;

        let airy_s =
            (r_s_12_sqr + rho_23_s_sqr + 2.0 * r_s_12 * rho_23_s * (phi_23_s + 2.0 * beta).cos())
                / (Spectrum::from(1.0)
                    + r_s_12_sqr * rho_23_s_sqr
                    + 2.0 * r_s_12 * rho_23_s * (phi_23_s + 2.0 * beta).cos());

        let airy_p =
            (r_p_12_sqr + rho_23_p_sqr + 2.0 * r_p_12 * rho_23_p * (phi_23_p + 2.0 * beta).cos())
                / (Spectrum::from(1.0)
                    + r_p_12_sqr * rho_23_p_sqr
                    + 2.0 * r_p_12 * rho_23_p * (phi_23_p + 2.0 * beta).cos());

        (airy_s + airy_p) * 0.5
    }
}

impl BsdfInterface for Iridescent {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, _sampler: &mut Sampler) -> Spectrum {
        // Check that we are on the correct side of the hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            Spectrum::zero()
        } else {
            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;

            self.airy_reflectance(&bsdf_rec)
        }
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        // The evaluation can only be non-zero if we explicitely requested for the discrete measure
        if bsdf_rec.measure != Measure::Dirac
            || Frame::cos_theta(&bsdf_rec.wi) <= 0.0
            || Frame::cos_theta(wo) <= 0.0
            || (reflect(&bsdf_rec.wi).dot(wo) - 1.0).abs() > 1e-3
        {
            Spectrum::zero()
        } else {
            self.airy_reflectance(&bsdf_rec)
        }
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> Float {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        // The pdf can only be non-zero if we explicitely requested for the discrete measure
        if bsdf_rec.measure != Measure::Dirac
            || Frame::cos_theta(&bsdf_rec.wi) <= 0.0
            || Frame::cos_theta(wo) <= 0.0
            || (reflect(&bsdf_rec.wi).dot(wo) - 1.0).abs() > 1e-3
        {
            0.0
        } else {
            1.0
        }
    }

    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        _sampler: &mut Sampler,
    ) -> (Spectrum, Float) {
        // Check that we are on the correct side of the hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            (Spectrum::zero(), 0.0)
        } else {
            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            (self.airy_reflectance(&bsdf_rec), 1.0)
        }
    }

    fn lobes(&self) -> BsdfLobe {
        BsdfLobe::DIRAC_REFLECTION | BsdfLobe::FRONT_SIDE
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::ui::{update_on_drag_or_lost_focus, ConfigurableUi},
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl ConfigurableUi for IridescentConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("eta exterior (constant spectrum)");
                    update_on_drag_or_lost_focus(
                        ui.add(egui::DragValue::new(&mut self.eta_ext).speed(0.1)),
                        &mut update_parent,
                    );
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("eta film(constant spectrum)");
                    update_on_drag_or_lost_focus(
                        ui.add(egui::DragValue::new(&mut self.eta_film).speed(0.1)),
                        &mut update_parent,
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("film thickness(constant spectrum)");
                    update_on_drag_or_lost_focus(
                        ui.add(egui::DragValue::new(&mut self.film_thickness).speed(0.1)),
                        &mut update_parent,
                    );
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("eta base(constant spectrum)");
                    update_on_drag_or_lost_focus(
                        ui.add(egui::DragValue::new(&mut self.eta_base).speed(0.1)),
                        &mut update_parent,
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("kappa base(constant spectrum)");
                    update_on_drag_or_lost_focus(
                        ui.add(egui::DragValue::new(&mut self.kappa_base).speed(0.1)),
                        &mut update_parent,
                    );
                });
            });
            update_parent
        }
    }
}
