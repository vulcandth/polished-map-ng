//! Interface magnification is independent of the display scale and the map zoom.
use super::*;
mod appearance;
pub(super) use appearance::{Appearance, high_contrast};
use serde::{Deserialize, Serialize};

pub(super) const MINIMUM: Vec2 = Vec2::new(335., 262.);

#[derive(Default, Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(super) enum Scale {
    #[default]
    Normal,
    Large,
    Largest,
}

impl Scale {
    pub const ALL: [Self; 3] = [Self::Normal, Self::Large, Self::Largest];
    pub const fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal (100%)",
            Self::Large => "Large (125%)",
            Self::Largest => "Extra Large (150%)",
        }
    }
    pub const fn factor(self) -> f32 {
        match self {
            Self::Normal => 1.,
            Self::Large => 1.25,
            Self::Largest => 1.5,
        }
    }
}

impl Editor {
    pub(super) fn select_scale(&mut self, ctx: &egui::Context, scale: Scale) {
        self.interface_scale = scale;
        ctx.set_zoom_factor(scale.factor());
    }

    pub(super) fn sync_scale(&mut self, ctx: &egui::Context) {
        // egui applies a new factor at the start of the next pass.
        let factor = self.interface_scale.factor();
        if self.canvas_scale == factor {
            return;
        }
        self.canvas_scroll *= self.canvas_scale / factor;
        self.canvas_scale = factor;
        self.canvas_pan.reset();
        self.cancel_sidebar_gesture();
        self.event_ui.cancel_drag();
        self.stroke.clear();
        self.scale_changed = true;
        // egui-winit converts this minimum to physical pixels with both scale factors.
        ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(MINIMUM));
        let current = ctx.content_rect().size();
        if !ctx.embed_viewports() && (current.x < MINIMUM.x || current.y < MINIMUM.y) {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(current.max(MINIMUM)));
        }
    }
}
