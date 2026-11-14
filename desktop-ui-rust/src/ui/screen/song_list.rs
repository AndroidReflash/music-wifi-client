use eframe::egui::{self, Align2, Color32, FontId, Layout, Sense, Ui, Vec2};

use crate::app::{update, App, Message};

use crate::ui::widgets::row_background;

const ROW_HEIGHT: f32 = 30.0;
const ROW_SPACING: f32 = 3.0;

pub fn song_list(app: &mut App, ui: &mut Ui, interface: Color32) {
    let current = app
        .snapshot
        .as_ref()
        .and_then(|s| s.track_index)
        .map(|i| i as usize)
        .or(app.selected_track);
    let items: Vec<(usize, String)> = app
        .visible_tracks()
        .into_iter()
        .map(|(index, track)| (index, track.track_name.clone()))
        .collect();
    let target = app.list_scroll_to.take();
    let force_offset_id = egui::Id::new("song_list_force_offset");

    ui.with_layout(Layout::left_to_right(egui::Align::Min), |ui| {
        ui.add_space(8.0);
        let scrollbar_width = 8.0;
        let gap = 8.0;
        let height = (ui.available_height() - 10.0).max(0.0);
        let list_width = (ui.available_width() - scrollbar_width - gap).max(60.0);

        let forced: Option<f32> = ui.ctx().data_mut(|d| d.get_temp(force_offset_id));

        let (outer_rect, _) = ui.allocate_exact_size(
            Vec2::new(scrollbar_width + gap + list_width, height),
            Sense::hover(),
        );
        let bar_rect = egui::Rect::from_min_size(outer_rect.min, Vec2::new(scrollbar_width, height));
        let list_rect = egui::Rect::from_min_max(
            egui::pos2(bar_rect.right() + gap, outer_rect.top()),
            outer_rect.max,
        );

        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(list_rect)
                .layout(Layout::top_down(egui::Align::Min)),
        );
        child.add_space(1.0);

        let mut scroll = egui::ScrollArea::vertical()
            .id_salt("song_list")
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .max_height((height - 1.0).max(0.0))
            .min_scrolled_height((height - 1.0).max(0.0));
        if let Some(offset) = forced {
            scroll = scroll.vertical_scroll_offset(offset);
        }

        let output = scroll.show(&mut child, |ui| {
            ui.spacing_mut().item_spacing.y = ROW_SPACING;
            for (_i, (index, name)) in items.iter().enumerate() {
                let (rect, response) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), ROW_HEIGHT),
                    Sense::click(),
                );
                if target == Some(*index) {
                    ui.scroll_to_rect(rect, Some(egui::Align::Center));
                }
                let selected = current == Some(*index);
                row_background(ui.painter(), rect, selected, response.hovered(), interface);
                let color = if selected { interface } else { Color32::WHITE };
                let painter = ui.painter().with_clip_rect(rect.shrink2(Vec2::new(8.0, 0.0)));
                painter.text(
                    rect.left_center() + Vec2::new(8.0, 0.0),
                    Align2::LEFT_CENTER,
                    name,
                    FontId::proportional(16.0),
                    color,
                );
                if response.clicked() {
                    update(app, Message::TrackPressed(*index));
                }
            }
            ui.add_space(10.0);
        });

        // consume forced offset after applying it once
        if forced.is_some() {
            ui.ctx().data_mut(|d| d.remove::<f32>(force_offset_id));
        }

        let content_height = output.content_size.y;
        let viewport_height = list_rect.height();
        let offset = output.state.offset().y.clamp(0.0, (content_height - viewport_height).max(0.0));

        if content_height > viewport_height + 0.5 {
            let track = bar_rect.shrink2(Vec2::new(2.0, 2.0));
            let max_offset = (content_height - viewport_height).max(0.0);
            let ratio = viewport_height / content_height;
            let thumb_h = (track.height() * ratio).max(24.0).min(track.height());
            let response = ui.interact(
                track,
                ui.make_persistent_id("song_scrollbar"),
                Sense::click_and_drag(),
            );
            if response.dragged() || response.clicked() {
                if let Some(pos) = response.interact_pointer_pos() {
                    let usable = (track.height() - thumb_h).max(1.0);
                    let rel = ((pos.y - track.top() - thumb_h * 0.5) / usable).clamp(0.0, 1.0);
                    let new_offset = rel * max_offset;
                    ui.ctx().data_mut(|d| d.insert_temp(force_offset_id, new_offset));
                }
            }
            let thumb_y = track.top()
                + (track.height() - thumb_h) * if max_offset <= 0.0 { 0.0 } else { offset / max_offset };
            let thumb = egui::Rect::from_min_size(
                egui::pos2(track.left(), thumb_y),
                Vec2::new(track.width(), thumb_h),
            );
            let painter = ui.painter();
            painter.rect_filled(track, 2.0, Color32::from_rgba_unmultiplied(255, 255, 255, 20));
            painter.rect_filled(thumb, 2.0, interface);
        }
    });
}
