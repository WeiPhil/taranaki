pub use transform2::*;
pub use transform3::*;

pub use na::Unit;

use crate::base::ScalarFloat;

const REGUL_EPSILON: ScalarFloat = 1e-6;

// We separate the transform definition into two submodule to avoid name collision in the macros
mod transform3 {

    use std::{
        fmt::Display,
        ops::{Mul, MulAssign},
    };

    use crate::{
        base::{
            configparsing::variants::{array3f_or_float, matrix_4x4},
            ray::{Ray, ShadowRay},
            vector::*,
            Float, ScalarFloat,
        },
        gen_anonymous_struct_config, gen_enum_config, gen_struct_config,
    };

    use na::{Matrix4, Projective3, Rotation3, Unit};

    use super::REGUL_EPSILON;

    #[cfg(feature = "forward_autodiff")]
    use crate::base::FloatTrait;

    // Typedefs for 3D Transforms
    pub type Matrix4f = Matrix4<ScalarFloat>;
    type Transform3f = Projective3<ScalarFloat>;
    type Rotation3f = Rotation3<ScalarFloat>;

    #[derive(Debug, Clone, Copy)]
    pub struct Transform3 {
        matrix: Matrix4f,
        inv_matrix: Matrix4f,
    }

    impl Display for Transform3 {
        fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(fmt, "{}", self.matrix)
        }
    }

    impl From<Transform3Config> for Transform3 {
        fn from(config: Transform3Config) -> Transform3 {
            let mut transform = Transform3::identity();

            // We apply transformations in the reverse order such that the listed transforms are applied in logical order
            for transform_config in config.0.into_iter().rev() {
                let next_transform: Transform3 = match transform_config {
                    Transform3VariantConfig::RawMatrix(config) => Transform3::raw(config.matrix),
                    Transform3VariantConfig::Scaling(config) => Transform3::scale(config.scale),
                    Transform3VariantConfig::Translation(config) => {
                        Transform3::translation(config.translate)
                    }
                    Transform3VariantConfig::Rotation(config) => {
                        Transform3::axis_rotation(Unit::new_normalize(config.axis), config.angle)
                    }
                    Transform3VariantConfig::Lookat(config) => {
                        Transform3::lookat(config.origin, config.target, config.up)
                    }
                };
                transform *= next_transform;
            }

            transform
        }
    }

    impl Transform3 {
        // we apply a simple trick to make non-invertible matrices invertible
        // by adding some epsilon*I. This works i -epsilon is not an eigenvalue
        // of the original matrix. We can just apply the logic until finding a
        // valid inverse.
        fn regularise(matrix: &mut Matrix4f, keep_homogenous: bool) {
            if matrix.try_inverse().is_none() {
                debug!("Regularised non-invertible transform");
                while matrix.try_inverse().is_none() {
                    matrix[(0, 0)] += REGUL_EPSILON;
                    matrix[(1, 1)] += REGUL_EPSILON;
                    matrix[(2, 2)] += REGUL_EPSILON;
                    if !keep_homogenous {
                        matrix[(3, 3)] -= REGUL_EPSILON;
                    }
                }
            }
        }

        pub fn matrix(&self) -> &Matrix4f {
            &self.matrix
        }

        pub fn inv_matrix(&self) -> &Matrix4f {
            &self.inv_matrix
        }

        /// Returns the inverse of Transform3
        pub fn inverse(&self) -> Transform3 {
            Transform3 {
                matrix: self.inv_matrix,
                inv_matrix: self.matrix,
            }
        }

        /// Returns the transpose of the Transform3
        pub fn transpose(&self) -> Transform3 {
            Transform3 {
                matrix: self.matrix.transpose(),
                inv_matrix: self.inv_matrix.transpose(),
            }
        }

        pub fn identity() -> Transform3 {
            Transform3 {
                matrix: Matrix4f::identity(),
                inv_matrix: Matrix4f::identity(),
            }
        }

        pub fn raw(mut matrix: Matrix4f) -> Transform3 {
            Transform3::regularise(&mut matrix, false);
            let transform = Transform3f::from_matrix_unchecked(matrix);

            Transform3 {
                matrix,
                inv_matrix: transform.inverse().into_inner(),
            }
        }

        pub fn translation(translation: Vector3f) -> Transform3 {
            Transform3 {
                matrix: Matrix4f::from_rows(&[
                    [1.0, 0.0, 0.0, ScalarFloat::from(translation.x)].into(),
                    [0.0, 1.0, 0.0, ScalarFloat::from(translation.y)].into(),
                    [0.0, 0.0, 1.0, ScalarFloat::from(translation.z)].into(),
                    [0.0, 0.0, 0.0, 1.0].into(),
                ]),
                inv_matrix: Matrix4f::from_rows(&[
                    [1.0, 0.0, 0.0, ScalarFloat::from(-translation.x)].into(),
                    [0.0, 1.0, 0.0, ScalarFloat::from(-translation.y)].into(),
                    [0.0, 0.0, 1.0, ScalarFloat::from(-translation.z)].into(),
                    [0.0, 0.0, 0.0, 1.0].into(),
                ]),
            }
        }

        pub fn scale(scale: Vector3f) -> Transform3 {
            let mut matrix = Matrix4f::from_rows(&[
                [ScalarFloat::from(scale.x), 0.0, 0.0, 0.0].into(),
                [0.0, ScalarFloat::from(scale.y), 0.0, 0.0].into(),
                [0.0, 0.0, ScalarFloat::from(scale.z), 0.0].into(),
                [0.0, 0.0, 0.0, 1.0].into(),
            ]);
            Transform3::regularise(&mut matrix, true);

            Transform3 {
                matrix,
                inv_matrix: Matrix4f::from_rows(&[
                    [1.0 / matrix[(0, 0)], 0.0, 0.0, 0.0].into(),
                    [0.0, 1.0 / matrix[(1, 1)], 0.0, 0.0].into(),
                    [0.0, 0.0, 1.0 / matrix[(2, 2)], 0.0].into(),
                    [0.0, 0.0, 0.0, 1.0].into(),
                ]),
            }
        }

        pub fn uniform_scale(mut scale: Float) -> Transform3 {
            if scale == 0.0 {
                debug!("Regularised non-invertible transform");
                scale += REGUL_EPSILON;
            }
            Transform3::scale(Vector3f::new(scale, scale, scale))
        }

        pub fn axis_rotation(axis: Unit<Vector3fs>, angle: ScalarFloat) -> Transform3 {
            let transform = Transform3f::from_matrix_unchecked(
                Rotation3f::from_axis_angle(&axis, angle.to_radians()).to_homogeneous(),
            );
            Transform3 {
                matrix: transform.into_inner(),
                inv_matrix: transform.inverse().into_inner(),
            }
        }

        pub fn perspective(aspect: Float, fovy: Float, znear: Float, zfar: Float) -> Transform3 {
            let tan_half_fov = 1.0 / (fovy * 0.5).tan();

            let mut matrix = Matrix4f::zeros();

            matrix[(0, 0)] = ScalarFloat::from(tan_half_fov);
            matrix[(1, 1)] = ScalarFloat::from(aspect * tan_half_fov);
            matrix[(2, 2)] = ScalarFloat::from(-(zfar + znear) / (zfar - znear));
            matrix[(2, 3)] = ScalarFloat::from(-(2.0 * zfar * znear) / (zfar - znear));
            matrix[(3, 2)] = ScalarFloat::from(1.0);

            let transform = Transform3f::from_matrix_unchecked(matrix);

            Transform3 {
                matrix: transform.into_inner(),
                inv_matrix: transform.inverse().into_inner(),
            }
        }

        pub fn lookat(origin: Point3fs, target: Point3fs, up: Vector3fs) -> Transform3 {
            // Camera direction looking at z
            let z_axis: Vector3fs = (target - origin).normalize();
            let x_axis: Vector3fs = up.normalize().cross(&z_axis).normalize();
            let y_axis: Vector3fs = z_axis.cross(&x_axis);

            #[rustfmt::skip]
            let lookat: Matrix4f = Matrix4f::new(x_axis.x,y_axis.x,z_axis.x,origin.x,
                                            x_axis.y,y_axis.y,z_axis.y,origin.y,
                                            x_axis.z,y_axis.z,z_axis.z,origin.z,
                                            0.0     ,0.0     ,0.0     ,1.0);

            let transform = Transform3f::from_matrix_unchecked(lookat);

            Transform3 {
                matrix: transform.into_inner(),
                inv_matrix: transform.inverse().into_inner(),
            }
        }

        pub fn transform_normal(&self, normal: &Normal3f) -> Normal3f {
            let (x, y, z) = (normal.x, normal.y, normal.z);
            let inverse = self.inv_matrix;

            Normal3f::new(
                inverse[(0, 0)] * x + inverse[(1, 0)] * y + inverse[(2, 0)] * z,
                inverse[(0, 1)] * x + inverse[(1, 1)] * y + inverse[(2, 1)] * z,
                inverse[(0, 2)] * x + inverse[(1, 2)] * y + inverse[(2, 2)] * z,
            )
            .normalize()
        }
    }

    macro_rules! impl_transform_mul_variant {
        ($self:ident,$other:ident; $withtype:ty => $result:block) => {
            impl Mul<$withtype> for Transform3 {
                type Output = $withtype;

                fn mul($self, $other: $withtype) -> $withtype {
                    $result
                }
            }

            impl Mul<$withtype> for &Transform3 {
                type Output = $withtype;

                fn mul($self, $other: $withtype) -> $withtype {
                    $result
                }
            }

            impl Mul<&$withtype> for Transform3 {
                type Output = $withtype;

                fn mul($self, $other: &$withtype) -> $withtype {
                    $result
                }
            }

            impl Mul<&$withtype> for &Transform3 {
                type Output = $withtype;

                fn mul($self, $other: &$withtype) -> $withtype {
                    $result
                }
            }
        };
    }

    impl_transform_mul_variant!(self, other; Transform3 => {
        Transform3 {
            matrix : self.matrix * other.matrix,
            inv_matrix: other.inv_matrix * self.inv_matrix,
        }
    });

    impl_transform_mul_variant!(self, vec; Vector3f => {
        let homogeneous = Vector4fs::from(vec.to_homogeneous());
        Vector3f::from((self.matrix * homogeneous).xyz())
    });

    impl_transform_mul_variant!(self, point; Point3f => {
        let homogeneous = Point4fs::from(point.to_homogeneous());
        Point3f::from((self.matrix * homogeneous).xyz())
    });

    impl_transform_mul_variant!(self, ray; Ray => {
        let mut transformed_ray = ray.clone();
        transformed_ray.update_with(self * ray.origin, self * ray.dir, false);
        transformed_ray
    });

    impl_transform_mul_variant!(self, ray; ShadowRay => {
        let mut transformed_ray = ray.clone();
        transformed_ray.update_with(self * ray.origin, self * ray.dir, false);
        transformed_ray
    });

    impl MulAssign for Transform3 {
        fn mul_assign(&mut self, rhs: Self) {
            self.matrix *= rhs.matrix;
            self.inv_matrix = rhs.inv_matrix * self.inv_matrix;
        }
    }

    // Different abstract representation of a 3d transform
    // used for scene configuration files
    gen_enum_config!(Transform3VariantConfig, {
        RawMatrix as "raw" : RawMatrixConfig,
        Scaling as "scaling" : ScalingConfig,
        Translation as "translation" : TranslationConfig,
        Rotation as "rotation" : RotationConfig,
        Lookat as "lookat" : LookatConfig,
    });

    gen_anonymous_struct_config!(Transform3Config for Transform3, {
        Vec<Transform3VariantConfig> = vec![Transform3VariantConfig::default()]
    });

    impl Default for Transform3VariantConfig {
        fn default() -> Self {
            Transform3VariantConfig::RawMatrix(RawMatrixConfig::default())
        }
    }

    // A raw matrix
    gen_struct_config!(RawMatrixConfig, {
        #[serde(deserialize_with = "matrix_4x4")]
        matrix: Matrix4f = Matrix4f::identity()
    });

    // A lookat transform interpreted as a left handed lookat transform but
    // internally converted to a right handed lookat for the renderer
    gen_struct_config!(LookatConfig, {
        origin: Point3fs = Point3fs::new(0.0,5.0,-5.0),
        target: Point3fs = Point3fs::origin(),
        up: Vector3fs = Vector3fs::new(0.0,1.0,0.0)
    });

    // A translation transform from a vector
    gen_struct_config!(TranslationConfig, {
        translate: Vector3f = Vector3f::new(0.0, 0.0, 0.0)
    });
    // A scaling transform from a vector
    gen_struct_config!(ScalingConfig, {
        #[serde(deserialize_with = "array3f_or_float")]
        scale: Vector3f = Vector3f::new(1.0, 1.0, 1.0)
    });
    // A rotation transform from an angle and an axis
    gen_struct_config!(RotationConfig, {
        axis : Vector3fs = Vector3fs::new(0.0,0.0,1.0),
        angle : ScalarFloat = 0.0
    });
}

mod transform2 {

    // Typedefs for 2D Transforms
    pub type Matrix3f = Matrix3<ScalarFloat>;
    type Transform2f = Projective2<ScalarFloat>;
    type Rotation2f = Rotation2<ScalarFloat>;

    use std::{
        fmt::Display,
        ops::{Mul, MulAssign},
    };

    use crate::{
        base::{vector::*, Float, ScalarFloat},
        gen_anonymous_struct_config, gen_enum_config, gen_struct_config,
    };

    use na::{Matrix3, Projective2, Rotation2};

    use super::REGUL_EPSILON;

    #[derive(Debug, Clone, Copy)]
    pub struct Transform2 {
        matrix: Matrix3f,
        inv_matrix: Matrix3f,
    }

    impl Display for Transform2 {
        fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(fmt, "{}", self.matrix)
        }
    }

    impl From<Transform2Config> for Transform2 {
        fn from(config: Transform2Config) -> Transform2 {
            let mut transform = Transform2::identity();

            // We apply transformations in the reverse order such that the listed transforms are applied in logical order
            for transform_config in config.0.into_iter().rev() {
                let next_transform: Transform2 = match transform_config {
                    Transform2VariantConfig::Scaling(config) => Transform2::scale(config.scale),
                    Transform2VariantConfig::Translation(config) => {
                        Transform2::translation(config.translate)
                    }
                    Transform2VariantConfig::Rotation(config) => Transform2::rotation(config.angle),
                };
                transform *= next_transform;
            }

            transform
        }
    }

    impl Transform2 {
        // we apply a simple trick to make non-invertible matrices invertible
        // by adding some epsilon*I. This works i -epsilon is not an eigenvalue
        // of the original matrix. We can just apply the logic until finding a
        // valid inverse.
        fn regularise(matrix: &mut Matrix3f, keep_homogenous: bool) {
            if matrix.try_inverse().is_none() {
                debug!("Regularised non-invertible transform");
                while matrix.try_inverse().is_none() {
                    matrix[(0, 0)] += REGUL_EPSILON;
                    matrix[(1, 1)] += REGUL_EPSILON;
                    if !keep_homogenous {
                        matrix[(2, 2)] -= REGUL_EPSILON;
                    }
                }
            }
        }

        pub fn matrix(&self) -> &Matrix3f {
            &self.matrix
        }

        /// Returns the inverse of Transform2
        pub fn inverse(&self) -> Transform2 {
            Transform2 {
                matrix: self.inv_matrix,
                inv_matrix: self.matrix,
            }
        }

        /// Returns the transpose of the Transform2
        pub fn transpose(&self) -> Transform2 {
            Transform2 {
                matrix: self.matrix.transpose(),
                inv_matrix: self.inv_matrix.transpose(),
            }
        }

        pub fn identity() -> Transform2 {
            Transform2 {
                matrix: Matrix3f::identity(),
                inv_matrix: Matrix3f::identity(),
            }
        }

        pub fn translation(translation: Vector2f) -> Transform2 {
            Transform2 {
                matrix: Matrix3f::from_rows(&[
                    [1.0, 0.0, ScalarFloat::from(translation.x)].into(),
                    [0.0, 1.0, ScalarFloat::from(translation.y)].into(),
                    [0.0, 0.0, 1.0].into(),
                ]),
                inv_matrix: Matrix3f::from_rows(&[
                    [1.0, 0.0, ScalarFloat::from(-translation.x)].into(),
                    [0.0, 1.0, ScalarFloat::from(-translation.y)].into(),
                    [0.0, 0.0, 1.0].into(),
                ]),
            }
        }

        pub fn scale(scale: Vector2f) -> Transform2 {
            let mut matrix = Matrix3f::from_rows(&[
                [ScalarFloat::from(scale.x), 0.0, 0.0].into(),
                [0.0, ScalarFloat::from(scale.y), 0.0].into(),
                [0.0, 0.0, 1.0].into(),
            ]);
            Transform2::regularise(&mut matrix, true);

            Transform2 {
                matrix,
                inv_matrix: Matrix3f::from_rows(&[
                    [1.0 / matrix[(0, 0)], 0.0, 0.0].into(),
                    [0.0, 1.0 / matrix[(1, 1)], 0.0].into(),
                    [0.0, 0.0, 1.0].into(),
                ]),
            }
        }

        pub fn uniform_scale(mut scale: Float) -> Transform2 {
            if scale == 0.0 {
                debug!("Regularised non-invertible transform");
                scale += REGUL_EPSILON;
            }
            Transform2::scale(Vector2f::new(scale, scale))
        }

        pub fn rotation(angle: ScalarFloat) -> Transform2 {
            let transform = Transform2f::from_matrix_unchecked(
                Rotation2f::new(angle.to_radians()).to_homogeneous(),
            );
            Transform2 {
                matrix: transform.into_inner(),
                inv_matrix: transform.inverse().into_inner(),
            }
        }
    }

    macro_rules! impl_transform_mul_variant {
        ($self:ident,$other:ident; $withtype:ty => $result:block) => {
            impl Mul<$withtype> for Transform2 {
                type Output = $withtype;

                fn mul($self, $other: $withtype) -> $withtype {
                    $result
                }
            }

            impl Mul<$withtype> for &Transform2 {
                type Output = $withtype;

                fn mul($self, $other: $withtype) -> $withtype {
                    $result
                }
            }

            impl Mul<&$withtype> for Transform2 {
                type Output = $withtype;

                fn mul($self, $other: &$withtype) -> $withtype {
                    $result
                }
            }

            impl Mul<&$withtype> for &Transform2 {
                type Output = $withtype;

                fn mul($self, $other: &$withtype) -> $withtype {
                    $result
                }
            }
        };
    }

    impl_transform_mul_variant!(self, other; Transform2 => {
        Transform2 {
            matrix : self.matrix * other.matrix,
            inv_matrix: other.inv_matrix * self.inv_matrix,
        }
    });

    impl_transform_mul_variant!(self, vec; Vector2f => {
        let homogeneous = Vector3fs::from(vec.to_homogeneous());
        Vector2f::from((self.matrix * homogeneous).xy())
    });

    impl_transform_mul_variant!(self, point; Point2f => {
        let homogeneous = Point3fs::from(point.to_homogeneous());
        Point2f::from((self.matrix * homogeneous).xy())
    });

    impl MulAssign for Transform2 {
        fn mul_assign(&mut self, rhs: Self) {
            self.matrix *= rhs.matrix;
            self.inv_matrix = rhs.inv_matrix * self.inv_matrix;
        }
    }

    // Different abstract representation of a 3d transform
    // used for scene configuration files
    gen_enum_config!(Transform2VariantConfig, {
        Scaling as "scaling" : Scaling2Config,
        Translation as "translation" : Translation2Config,
        Rotation as "rotation" : Rotation2Config,
    });

    gen_anonymous_struct_config!(Transform2Config for Transform2, {
        Vec<Transform2VariantConfig> = vec![Transform2VariantConfig::Scaling(Scaling2Config::default())]
    });

    // A translation transform from a vector
    gen_struct_config!(Translation2Config, {
        translate: Vector2f = Vector2f::new(0.0, 0.0)
    });
    // A scaling transform from a vector
    gen_struct_config!(Scaling2Config, {
        scale: Vector2f = Vector2f::new(1.0, 1.0)
    });
    // A rotation transform from an angle and an axis
    gen_struct_config!(Rotation2Config, { angle: ScalarFloat = 0.0 });
}

#[cfg(feature = "gui")]
mod gui {
    use super::{transform2::*, transform3::*};

    use crate::{
        base::configparsing::{
            ui::{update_on_drag_or_lost_focus, ConfigurableUi, UpdateWith},
            Configurable, TnkiConfigId,
        },
        scene::SceneEdit,
    };

    use std::collections::HashMap;

    #[derive(PartialEq, Clone)]
    enum Transform3Type {
        RawMatrix,
        Scaling,
        Translation,
        Rotation,
        Lookat,
    }

    impl UpdateWith<Transform3Config> for Transform3 {}
    impl UpdateWith<Transform2Config> for Transform2 {}

    impl ConfigurableUi for Transform3VariantConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;
            let config_id = self.id();

            let mut transform_replace = None;
            macro_rules! transform_configurable_ui {
                ($(($transformvariant:ident,$transform_name:expr)),+) => {
                    match self {
                        $(Transform3VariantConfig::$transformvariant(config) => {
                            egui::CollapsingHeader::new($transform_name)
                                .default_open(true)
                                .id_source(config_id)
                                .show(ui, |ui| {
                                    update_parent = config.configurable_ui(ui, ctx, scene_edits) || update_parent;

                                    ui.add_space(4.0);
                                    egui::ComboBox::from_id_source(format!("combobox_transform: {:?}", config_id))
                                    .selected_text("Replace Transform")
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut transform_replace, Some(Transform3Type::Translation),"Translation");
                                        ui.selectable_value(&mut transform_replace, Some(Transform3Type::Scaling), "Scaling");
                                        ui.selectable_value(&mut transform_replace, Some(Transform3Type::Rotation), "Rotation");
                                        ui.selectable_value(&mut transform_replace, Some(Transform3Type::Lookat), "Look At");
                                        ui.selectable_value(&mut transform_replace, Some(Transform3Type::RawMatrix), "Raw Matrix");
                                    });
                                });
                        }),+
                    }
                }
            }

            transform_configurable_ui!(
                (RawMatrix, "Raw Matrix"),
                (Scaling, "Scaling"),
                (Translation, "Translation"),
                (Rotation, "Rotation"),
                (Lookat, "Look At")
            );

            if let Some(transform_type) = transform_replace {
                let new_default_transform = match transform_type {
                    Transform3Type::Translation => TranslationConfig::default().into(),
                    Transform3Type::Scaling => ScalingConfig::default().into(),
                    Transform3Type::Rotation => RotationConfig::default().into(),
                    Transform3Type::Lookat => LookatConfig::default().into(),
                    Transform3Type::RawMatrix => RawMatrixConfig::default().into(),
                };
                update_parent = true;
                *self = new_default_transform;
            }

            update_parent
        }
    }

    impl ConfigurableUi for Transform3Config {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            egui::CollapsingHeader::new("Transforms")
                .default_open(true)
                .id_source(format!("{:?}", self))
                .show(ui, |ui| {
                    let mut to_delete = None;
                    for (idx, transform_config) in &mut self.0.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            if ui
                                .add(egui::Button::new(
                                    egui::RichText::new("🗑")
                                        .color(egui::Color32::from_rgb(200, 100, 100)),
                                ))
                                .clicked()
                            {
                                to_delete = Some(idx);
                            }

                            update_parent = transform_config.configurable_ui(ui, ctx, scene_edits)
                                || update_parent;
                        });
                    }
                    if let Some(to_delete) = to_delete {
                        self.0.remove(to_delete);
                        update_parent = true;
                        // Always keep at least an identity matrix
                        if self.0.is_empty() {
                            self.0.push(Transform3VariantConfig::RawMatrix(
                                RawMatrixConfig::default(),
                            ));
                        }
                    }

                    if ui.button("➕").clicked() {
                        self.0.push(Transform3VariantConfig::RawMatrix(
                            RawMatrixConfig::default(),
                        ));
                    }
                });

            update_parent
        }
    }

    #[derive(PartialEq, Clone)]
    enum Transform2Type {
        Scaling,
        Translation,
        Rotation,
    }

    impl ConfigurableUi for Transform2VariantConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;
            let config_id = self.id();

            let mut transform_replace = None;
            macro_rules! transform_configurable_ui {
                ($(($transformvariant:ident,$transform_name:expr)),+) => {
                    match self {
                        $(Transform2VariantConfig::$transformvariant(config) => {
                            egui::CollapsingHeader::new($transform_name)
                                .default_open(true)
                                .id_source(config_id)
                                .show(ui, |ui| {
                                    update_parent = config.configurable_ui(ui, ctx, scene_edits) || update_parent;

                                    ui.add_space(4.0);
                                    egui::ComboBox::from_id_source(format!("combobox_transform: {:?}", config_id))
                                    .selected_text("Replace Transform")
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut transform_replace, Some(Transform2Type::Translation),"Translation");
                                        ui.selectable_value(&mut transform_replace, Some(Transform2Type::Scaling), "Scaling");
                                        ui.selectable_value(&mut transform_replace, Some(Transform2Type::Rotation), "Rotation");
                                    });
                                });
                        }),+
                    }
                }
            }

            transform_configurable_ui!(
                (Scaling, "Scaling"),
                (Translation, "Translation"),
                (Rotation, "Rotation")
            );

            if let Some(transform_type) = transform_replace {
                let new_default_transform = match transform_type {
                    Transform2Type::Translation => Translation2Config::default().into(),
                    Transform2Type::Scaling => Scaling2Config::default().into(),
                    Transform2Type::Rotation => Rotation2Config::default().into(),
                };
                update_parent = true;
                *self = new_default_transform;
            }

            update_parent
        }
    }

    impl ConfigurableUi for Transform2Config {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            egui::CollapsingHeader::new("Transforms")
                .default_open(true)
                .id_source(format!("{:?}", self))
                .show(ui, |ui| {
                    let mut to_delete = None;
                    for (idx, transform_config) in &mut self.0.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            if ui
                                .add(egui::Button::new(
                                    egui::RichText::new("🗑")
                                        .color(egui::Color32::from_rgb(200, 100, 100)),
                                ))
                                .clicked()
                            {
                                to_delete = Some(idx);
                            }

                            update_parent = transform_config.configurable_ui(ui, ctx, scene_edits)
                                || update_parent;
                        });
                    }
                    if let Some(to_delete) = to_delete {
                        self.0.remove(to_delete);
                        update_parent = true;
                        // Always keep at least an identity matrix
                        if self.0.is_empty() {
                            self.0
                                .push(Transform2VariantConfig::Scaling(Scaling2Config::default()));
                        }
                    }

                    if ui.button("➕").clicked() {
                        self.0
                            .push(Transform2VariantConfig::Scaling(Scaling2Config::default()));
                    }
                });

            update_parent
        }
    }

    impl ConfigurableUi for RawMatrixConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::Context,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;
            ui.horizontal(|ui| {
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.matrix[(0, 0)]).speed(0.01)),
                    &mut update_parent,
                );
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.matrix[(0, 1)]).speed(0.01)),
                    &mut update_parent,
                );
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.matrix[(0, 2)]).speed(0.01)),
                    &mut update_parent,
                );
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.matrix[(0, 3)]).speed(0.01)),
                    &mut update_parent,
                );
            });
            ui.horizontal(|ui| {
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.matrix[(1, 0)]).speed(0.01)),
                    &mut update_parent,
                );
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.matrix[(1, 1)]).speed(0.01)),
                    &mut update_parent,
                );
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.matrix[(1, 2)]).speed(0.01)),
                    &mut update_parent,
                );
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.matrix[(1, 3)]).speed(0.01)),
                    &mut update_parent,
                );
            });
            ui.horizontal(|ui| {
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.matrix[(2, 0)]).speed(0.01)),
                    &mut update_parent,
                );
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.matrix[(2, 1)]).speed(0.01)),
                    &mut update_parent,
                );
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.matrix[(2, 2)]).speed(0.01)),
                    &mut update_parent,
                );
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.matrix[(2, 3)]).speed(0.01)),
                    &mut update_parent,
                );
            });
            ui.horizontal(|ui| {
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.matrix[(3, 0)]).speed(0.01)),
                    &mut update_parent,
                );
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.matrix[(3, 1)]).speed(0.01)),
                    &mut update_parent,
                );
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.matrix[(3, 2)]).speed(0.01)),
                    &mut update_parent,
                );
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.matrix[(3, 3)]).speed(0.01)),
                    &mut update_parent,
                );
            });
            update_parent
        }
    }

    impl ConfigurableUi for LookatConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::Context,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("origin");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.origin[0])
                                .speed(0.01)
                                .prefix("x: "),
                        ),
                        &mut update_parent,
                    );

                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.origin[1])
                                .speed(0.01)
                                .prefix("y: "),
                        ),
                        &mut update_parent,
                    );
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.origin[2])
                                .speed(0.01)
                                .prefix("z: "),
                        ),
                        &mut update_parent,
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("target");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.target[0])
                                .speed(0.01)
                                .prefix("x: "),
                        ),
                        &mut update_parent,
                    );

                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.target[1])
                                .speed(0.01)
                                .prefix("y: "),
                        ),
                        &mut update_parent,
                    );
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.target[2])
                                .speed(0.01)
                                .prefix("z: "),
                        ),
                        &mut update_parent,
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("up");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.up[0])
                                .speed(0.01)
                                .prefix("x: "),
                        ),
                        &mut update_parent,
                    );

                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.up[1])
                                .speed(0.01)
                                .prefix("y: "),
                        ),
                        &mut update_parent,
                    );
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.up[2])
                                .speed(0.01)
                                .prefix("z: "),
                        ),
                        &mut update_parent,
                    );
                });
            });
            update_parent
        }
    }

    impl ConfigurableUi for TranslationConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::Context,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;
            ui.horizontal(|ui| {
                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut self.translate[0])
                            .speed(0.01)
                            .prefix("x: "),
                    ),
                    &mut update_parent,
                );

                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut self.translate[1])
                            .speed(0.01)
                            .prefix("y: "),
                    ),
                    &mut update_parent,
                );

                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut self.translate[2])
                            .speed(0.01)
                            .prefix("z: "),
                    ),
                    &mut update_parent,
                );
            });

            update_parent
        }
    }

    impl ConfigurableUi for ScalingConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::Context,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;
            ui.horizontal(|ui| {
                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut self.scale[0])
                            .speed(0.01)
                            .prefix("x: "),
                    ),
                    &mut update_parent,
                );

                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut self.scale[1])
                            .speed(0.01)
                            .prefix("y: "),
                    ),
                    &mut update_parent,
                );

                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut self.scale[2])
                            .speed(0.01)
                            .prefix("z: "),
                    ),
                    &mut update_parent,
                );
            });

            update_parent
        }
    }

    impl ConfigurableUi for RotationConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::Context,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("axis");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.axis[0])
                                .speed(1.0)
                                .prefix("x: "),
                        ),
                        &mut update_parent,
                    );
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.axis[1])
                                .speed(1.0)
                                .prefix("y: "),
                        ),
                        &mut update_parent,
                    );
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.axis[2])
                                .speed(1.0)
                                .prefix("z: "),
                        ),
                        &mut update_parent,
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("angle");
                    update_on_drag_or_lost_focus(
                        ui.add(egui::DragValue::new(&mut self.angle).speed(1.0).suffix("°")),
                        &mut update_parent,
                    );
                });
            });
            update_parent
        }
    }

    impl ConfigurableUi for Translation2Config {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::Context,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;
            ui.horizontal(|ui| {
                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut self.translate[0])
                            .speed(0.01)
                            .prefix("x: "),
                    ),
                    &mut update_parent,
                );

                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut self.translate[1])
                            .speed(0.01)
                            .prefix("y: "),
                    ),
                    &mut update_parent,
                );
            });

            update_parent
        }
    }

    impl ConfigurableUi for Scaling2Config {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::Context,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;
            ui.horizontal(|ui| {
                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut self.scale[0])
                            .speed(0.01)
                            .prefix("x: "),
                    ),
                    &mut update_parent,
                );

                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut self.scale[1])
                            .speed(0.01)
                            .prefix("y: "),
                    ),
                    &mut update_parent,
                );
            });

            update_parent
        }
    }

    impl ConfigurableUi for Rotation2Config {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::Context,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("angle");
                    update_on_drag_or_lost_focus(
                        ui.add(egui::DragValue::new(&mut self.angle).speed(1.0).suffix("°")),
                        &mut update_parent,
                    );
                });
            });
            update_parent
        }
    }
}
