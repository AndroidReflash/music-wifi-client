use std::f32::consts::PI;

use eframe::egui::{Color32, Painter, Pos2, Rect, Vec2};

use crate::app::App;

use crate::ui::theme::alpha;

pub fn draw(ui: &mut eframe::egui::Ui, app: &App, rect: Rect, center: Pos2, interface: Color32) {
    if !app.settings.show_visualizer {
        return;
    }
    let bands = if app.playback.smoothed_bands.is_empty() && !app.playback.bands.is_empty() {
        smooth_preview(&app.playback.bands)
    } else {
        app.playback.smoothed_bands.clone()
    };
    if bands.is_empty() {
        return;
    }
    let painter = ui.painter().with_clip_rect(rect);
    let color = alpha(interface, 76);
    if app.settings.visualizer_ring {
        draw_ring(&painter, &bands, color, rect, center);
    } else {
        draw_bars(&painter, &bands, color, rect);
    }
}

pub fn smooth_preview(bands: &[f64]) -> Vec<f32> {
    let keep = ((bands.len() as f32) * 0.3) as usize;
    let src = if bands.len() > keep {
        &bands[..bands.len() - keep]
    } else {
        bands
    };
    let total = 180usize;
    let mut out = Vec::with_capacity(total);
    for i in 0..total {
        let t = if total <= 1 { 0.0 } else { i as f32 / (total - 1) as f32 };
        let curved = t.powf(0.45);
        let exact = curved * (src.len().saturating_sub(1) as f32);
        let lo = (exact.floor() as usize).min(src.len().saturating_sub(1));
        let hi = (lo + 1).min(src.len().saturating_sub(1));
        let frac = exact - lo as f32;
        let v = if src.is_empty() {
            0.0
        } else {
            src[lo] as f32 + (src[hi] as f32 - src[lo] as f32) * frac
        };
        out.push(v.max(0.0));
    }
    out
}

pub fn smooth_bands(current: &mut Vec<f32>, bands: &[f64]) {
    let target = smooth_preview(bands);
    if current.len() != target.len() {
        *current = target;
        return;
    }
    for (c, t) in current.iter_mut().zip(target.iter()) {
        if *t > *c {
            *c += (*t - *c) * 0.7;
        } else {
            *c += (*t - *c) * 0.18;
        }
    }
}

fn draw_bars(painter: &Painter, bands: &[f32], color: Color32, rect: Rect) {
    let total = 180usize.min(bands.len());
    if total == 0 {
        return;
    }
    let half = total / 2;
    let mut values: Vec<f32> = bands[..half].iter().copied().rev().collect();
    values.extend_from_slice(&bands[..(total - half)]);
    let total = values.len();
    let gap = 1.5;
    let width = rect.width() - gap * (total.saturating_sub(1) as f32);
    let band_w = (width / total as f32).max(1.0);
    let center_y = rect.center().y;
    for (i, amp) in values.iter().enumerate() {
        let loud = amp.max(0.0).powf(0.4);
        let h = (loud * rect.height()).clamp(1.0, rect.height());
        let x = rect.left() + i as f32 * (band_w + gap);
        let y = center_y - h / 2.0;
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(x, y), Vec2::new(band_w.max(1.0), h)),
            0.0,
            color,
        );
    }
}

fn draw_ring(painter: &Painter, bands: &[f32], color: Color32, rect: Rect, center: Pos2) {
    let total = 180usize.min(bands.len());
    if total == 0 {
        return;
    }
    let side = rect.width().min(rect.height());
    let inner = side * 0.24;
    let outer = side * 0.5;
    let max_len = (outer - inner).max(0.0);
    let spacing = (2.0 * PI * inner) / total as f32;
    let thickness = (spacing * 0.5).max(1.0);
    let stroke = eframe::egui::Stroke::new(thickness, color);
    for (i, amp) in bands[..total].iter().enumerate() {
        let t = i as f32 / (total.saturating_sub(1).max(1) as f32);
        let freq_w = 1.0 + 0.3 * t.powf(1.5);
        let loud = amp.max(0.0).powf(0.4) * freq_w;
        let len = (loud * max_len).clamp(1.0, max_len);
        let angle = ((i as f32 + 0.5) * 360.0 / total as f32 - 90.0) * PI / 180.0;
        let dir = Vec2::new(angle.cos(), angle.sin());
        painter.line_segment(
            [
                center + dir * inner,
                center + dir * (inner + len),
            ],
            stroke,
        );
    }
}
