use tacita::context::Context;
use tacita::ScrollFlags;

#[derive(Default)]
pub struct Menu {
    show_status: bool,
    blue_background: bool,
}

impl Menu {
    pub fn draw(&mut self, ctx: &mut Context) {
        ctx.ui().window("Settings", ScrollFlags::NONE, |ui| {
            ui.checkbox("Show status", &mut self.show_status);
            ui.checkbox("Blue background", &mut self.blue_background);
            if self.show_status {
                ui.label("Menu is running.");
            }
        });
    }

    pub fn background(&self) -> [f32; 4] {
        if self.blue_background {
            [0.07, 0.18, 0.33, 1.0]
        } else {
            [0.03, 0.03, 0.05, 1.0]
        }
    }
}
