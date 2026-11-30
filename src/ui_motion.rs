//! Shared, event-driven Aurora motion. No idle animation or background timer.
use egui::{Color32, Context, Id, Painter, Rect, Shape, Stroke, Vec2};

const REDUCED: &str = "luavexa_reduce_motion";

pub fn configure(ctx: &Context, reduced: bool) {
    ctx.data_mut(|data| data.insert_temp(Id::new(REDUCED), reduced));
    let duration = if reduced { 0.0 } else { 0.22 };
    if ctx.global_style().animation_time != duration {
        let mut style = (*ctx.global_style()).clone();
        style.animation_time = duration;
        ctx.set_global_style(style);
    }
}

pub fn reduced(ctx: &Context) -> bool {
    ctx.data(|data| data.get_temp::<bool>(Id::new(REDUCED))).unwrap_or(true)
}

pub fn value(ctx: &Context, id: Id, target: f32, seconds: f32) -> f32 {
    ctx.animate_value_with_time(id, target, if reduced(ctx) { 0.0 } else { seconds })
}

pub fn toggle(ctx: &Context, id: Id, on: bool, seconds: f32) -> f32 {
    value(ctx, id, u8::from(on) as f32, seconds)
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

pub fn entrance(ctx: &Context, started: f64, delay: f32, seconds: f32) -> f32 {
    if reduced(ctx) {
        return 1.0;
    }
    let elapsed = (ctx.input(|input| input.time) - started) as f32 - delay;
    let progress = (elapsed / seconds.max(0.001)).clamp(0.0, 1.0);
    if progress < 1.0 {
        ctx.request_repaint();
    }
    ease_out(progress)
}

pub fn reveal(ctx: &Context, id: Id, version: Id, seconds: f32) -> f32 {
    let now = ctx.input(|input| input.time);
    let frame = ctx.cumulative_frame_nr();
    let started = ctx.data_mut(|data| {
        let previous = data.get_temp::<(Id, f64, u64)>(id);
        let state = previous.filter(|(old, _, seen)| *old == version && frame <= seen.saturating_add(1))
            .map(|(_, started, _)| (version, started, frame)).unwrap_or((version, now, frame));
        data.insert_temp(id, state);
        state.1
    });
    entrance(ctx, started, 0.0, seconds)
}

pub fn caret(painter: &Painter, rect: Rect, open: f32, color: Color32) {
    let rotation = egui::emath::Rot2::from_angle(open * std::f32::consts::FRAC_PI_2);
    let radius = rect.width().min(rect.height()) * 0.28;
    let points = [Vec2::new(-0.55, -1.0), Vec2::new(0.85, 0.0), Vec2::new(-0.55, 1.0)]
        .map(|point| rect.center() + rotation * (point * radius));
    painter.add(Shape::convex_polygon(points.to_vec(), color, Stroke::NONE));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_entrance_restarts_after_it_was_hidden() {
        let ctx = Context::default();
        let id = Id::new("panel");
        for (time, visible, restarted) in [(0.0, true, true), (0.1, true, false), (0.2, false, false), (0.3, true, true)] {
            let mut output = ctx.run_ui(egui::RawInput { time: Some(time), ..Default::default() }, |_| {
                configure(&ctx, false);
                if visible {
                    let progress = reveal(&ctx, id, id, 0.3);
                    if restarted {
                        assert_eq!(progress, 0.0);
                    } else {
                        assert!(progress > 0.0 && progress < 1.0);
                    }
                }
            });
            output.textures_delta.clear();
        }
    }

    #[test]
    fn entrance_finishes_and_reduced_motion_has_no_delay() {
        let ctx = Context::default();
        for (time, reduced_motion, expected) in [(0.0, false, 0.0), (0.1, true, 1.0), (1.0, false, 1.0)] {
            let mut output = ctx.run_ui(egui::RawInput { time: Some(time), ..Default::default() }, |_| {
                configure(&ctx, reduced_motion);
                assert_eq!(entrance(&ctx, 0.0, 0.05, 0.3), expected);
                assert_eq!(ctx.global_style().animation_time, if reduced_motion { 0.0 } else { 0.22 });
            });
            output.textures_delta.clear();
        }
    }
}
