use std::collections::HashMap;

use taranaki_core::{
    base::{
        configparsing::{ui::update_on_drag_or_lost_focus, TnkiConfigId},
        transform::{
            RawMatrixConfig, Transform3, Transform3Config, Transform3VariantConfig,
            TranslationConfig,
        },
        vector::{Vector3f, Zero},
        Float,
    },
    scene::SceneEdit,
    sensors::SensorConfig,
};

use taranaki_core::base::configparsing::Configurable;
pub struct FlyCam {
    active: bool,
    speed: Float,
    sensitivity: Float,
    yaw: Float,
    pitch: Float,
    roll: Float,
    position: Vector3f,
    cam_transform: Transform3,
    initial_transforms: Option<Vec<Transform3VariantConfig>>,
}

impl FlyCam {
    pub fn new() -> FlyCam {
        FlyCam {
            active: false,
            speed: Float::from(1.0),
            sensitivity: Float::from(1.0),
            yaw: Float::from(0.0),
            pitch: Float::from(0.0),
            roll: Float::from(0.0),
            position: Vector3f::zero(),
            cam_transform: Transform3::translation(Vector3f::new(0.0, 5.0, 5.0)),
            initial_transforms: None,
        }
    }

    pub fn active(&self) -> bool {
        self.active
    }

    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    fn position_from_transform(transform: Transform3) -> Vector3f {
        // let x = transform.matrix()[(0, 3)];
        // let y = transform.matrix()[(1, 3)];
        // let z = transform.matrix()[(2, 3)];
        transform.matrix().column(3).xyz()
    }

    pub fn update(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        sensor_config: &mut SensorConfig,
        scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
    ) {
        let mut settings_changed = false;
        ui.group(|ui| {
            ui.vertical_centered_justified(|ui| {
                ui.label("Camera settings");
                ui.horizontal(|ui| {
                    ui.label("Sensitivity");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.sensitivity)
                                .clamp_range(0.0f32..=10.0)
                                .speed(0.05),
                        ),
                        &mut settings_changed,
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("Speed");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.speed)
                                .clamp_range(0.0f32..=10.0)
                                .speed(0.05),
                        ),
                        &mut settings_changed,
                    );
                });
            });
        });

        let persp_transform = &mut sensor_config.as_perspective_mut().unwrap().to_world;

        if self.initial_transforms.is_none() {
            self.initial_transforms = Some(persp_transform.0.clone());
        }
        // calculate movement direction
        // TODO: predicted as fps
        let distance = self.speed * ctx.input().predicted_dt;
        let dx = self.yaw.sin() * distance;
        let dz = self.yaw.cos() * distance;
        //float dy = (float)Math.Sin(Pitch) * distance;
        let mut movement = Vector3f::zero();
        let mut update = false;
        // check keys
        if ctx.input().key_down(egui::Key::W) {
            movement.x -= dx;
            movement.z += dz;
            update = true;
        }
        if ctx.input().key_down(egui::Key::S) {
            movement.x += dx;
            movement.z -= dz;
            update = true;
        }
        if ctx.input().key_down(egui::Key::A) {
            movement.x -= dz;
            movement.z -= dx;
            update = true;
        }
        if ctx.input().key_down(egui::Key::D) {
            movement.x += dz;
            movement.z += dx;
            update = true;
        }
        if ctx.input().key_down(egui::Key::Q) {
            movement.y += distance;
            update = true;
        }
        if ctx.input().key_down(egui::Key::E) {
            movement.y -= distance;
            update = true;
        }
        self.position += movement;
        // view direction
        let mouse_delta = ctx.input().pointer.delta();
        if ctx
            .input()
            .pointer
            .button_down(egui::PointerButton::Primary)
        {
            self.yaw -= mouse_delta.x * self.sensitivity;
            self.pitch -= mouse_delta.y * self.sensitivity;
            update = true;
            // ctx.Input.CenterMouseInWindow();
        }

        if update {
            // transPos.Multiply(-1);
            let mut t = Transform3::translation(self.position);
            t *= Transform3::axis_rotation(Vector3f::y_axis(), self.yaw); // left-right rotation
            t *= Transform3::axis_rotation(Vector3f::x_axis(), self.pitch); // left-right rotation
            t *= Transform3::axis_rotation(Vector3f::z_axis(), self.roll); // left-right rotation

            if let Some(p) = sensor_config.as_perspective_mut() {
                let mut new_transforms = self.initial_transforms.clone().unwrap();
                new_transforms.push(Transform3VariantConfig::RawMatrix(RawMatrixConfig::new(
                    *t.matrix(),
                )));
                p.to_world = Transform3Config(new_transforms).into();
            }

            let sensor_config_clone = sensor_config.clone();

            scene_edits.insert(
                sensor_config_clone.id(),
                Box::new(move |scene| scene.replace_sensor(sensor_config_clone)),
            );
        }
    }
}
