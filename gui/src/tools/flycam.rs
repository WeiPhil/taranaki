use std::collections::HashMap;

use taranaki_core::{
    base::{
        configparsing::{ui::update_on_drag_or_lost_focus, TnkiConfigId},
        transform::{Matrix4f, RawMatrixConfig, Transform3, Transform3VariantConfig, Unit},
        vector::{Vector3f, Vector3fs, Vector4fs},
        Float, ScalarFloat,
    },
    scene::SceneEdit,
    sensors::SensorConfig,
};

use taranaki_core::base::configparsing::Configurable;

pub struct FlyCam {
    active: bool,
    speed: Float,
    sensitivity: Float,
    inv_camera_mat: Matrix4f,
}

impl FlyCam {
    pub fn new() -> FlyCam {
        FlyCam {
            active: false,
            speed: Float::from(10.0),
            sensitivity: Float::from(1.0),
            inv_camera_mat: Matrix4f::identity(),
        }
    }

    pub fn active(&self) -> bool {
        self.active
    }

    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    fn move_camera_local(&mut self, local_dir: Vector3f, time_delta: ScalarFloat) {
        self.inv_camera_mat = Transform3::translation(local_dir * self.speed * time_delta).matrix()
            * self.inv_camera_mat;
    }

    fn rotate_camera(&mut self, mouse_delta_x: ScalarFloat, mouse_delta_y: ScalarFloat) {
        let global_up = Vector3fs::new(0.0, 1.0, 0.0);

        self.inv_camera_mat = Transform3::axis_rotation(
            -Vector3fs::x_axis(),
            mouse_delta_y * ScalarFloat::from(self.sensitivity * self.sensitivity),
        )
        .matrix()
            * self.inv_camera_mat;
        let local_up = (self.inv_camera_mat
            * Vector4fs::new(global_up.x, global_up.y, global_up.z, 0.0))
        .xyz();
        self.inv_camera_mat = Transform3::axis_rotation(
            Unit::new_unchecked(local_up),
            mouse_delta_x * ScalarFloat::from(self.sensitivity * self.sensitivity),
        )
        .matrix()
            * self.inv_camera_mat;
    }

    pub fn update_ui(&mut self, ui: &mut egui::Ui) {
        let mut settings_changed = false;
        egui::Window::new("🎥 FlyCam Settings")
            .open(&mut self.active)
            .show(ui.ctx(), |ui| {
                ui.vertical_centered_justified(|ui| {
                    ui.horizontal(|ui| {
                        update_on_drag_or_lost_focus(
                            ui.add(
                                egui::Slider::new(
                                    &mut self.sensitivity,
                                    Float::from(0.0)..=Float::from(5.0),
                                )
                                .step_by(0.05)
                                .text("Sensitivity"),
                            ),
                            &mut settings_changed,
                        );
                    });
                    ui.horizontal(|ui| {
                        update_on_drag_or_lost_focus(
                            ui.add(
                                egui::Slider::new(
                                    &mut self.speed,
                                    Float::from(0.0)..=Float::from(1000.0),
                                )
                                .step_by(0.5)
                                .text("Speed"),
                            ),
                            &mut settings_changed,
                        );
                    });
                });
            });
    }

    pub fn update_camera(
        &mut self,
        response: egui::Response,
        ctx: &egui::Context,
        sensor_config: &mut SensorConfig,
        scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
    ) {
        let transform_config = match sensor_config {
            SensorConfig::Perspective(perspective) => &mut perspective.to_world,
            SensorConfig::Thinlens(thinlens) => &mut thinlens.to_world,
        };

        let time_delta = ctx.input().predicted_dt;
        let current_transform: Transform3 = transform_config.clone().into();

        self.inv_camera_mat = *current_transform.inv_matrix();

        let mut update = false;
        if ctx.input().key_down(egui::Key::W) {
            self.move_camera_local(-Vector3f::z(), time_delta);
            update = true;
        }
        if ctx.input().key_down(egui::Key::S) {
            self.move_camera_local(Vector3f::z(), time_delta);
            update = true;
        }
        if ctx.input().key_down(egui::Key::A) {
            self.move_camera_local(-Vector3f::x(), time_delta);
            update = true;
        }
        if ctx.input().key_down(egui::Key::D) {
            self.move_camera_local(Vector3f::x(), time_delta);
            update = true;
        }
        if ctx.input().key_down(egui::Key::Q) {
            self.move_camera_local(-Vector3f::y(), time_delta);
            update = true;
        }
        if ctx.input().key_down(egui::Key::E) {
            self.move_camera_local(Vector3f::y(), time_delta);
            update = true;
        }

        if response.dragged_by(egui::PointerButton::Primary) {
            let drag_delta = response.drag_delta();
            self.rotate_camera(drag_delta.x, drag_delta.y);
            update = true;
        }

        if update {
            // Replace current transform with a single one
            transform_config.0 = vec![Transform3VariantConfig::RawMatrix(RawMatrixConfig::new(
                self.inv_camera_mat.try_inverse().unwrap(),
            ))];
            let sensor_config_clone = sensor_config.clone();
            scene_edits.insert(
                sensor_config_clone.id(),
                Box::new(move |scene| scene.replace_sensor(sensor_config_clone)),
            );
        }
    }
}
