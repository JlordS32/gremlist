use eframe::egui::{
    self, Align2, Color32, CursorIcon, Id, Painter, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2,
    pos2, vec2,
};

use crate::{
    rows::Ink,
    skin::{Dress, readable},
    smooth,
};

#[derive(Clone, Copy)]
pub enum Icon {
    Plus,
    Menu,
    Close,
    Bin,
    Brush,
    Board,
    Back,
    Dice,
    Pin,
    Note,
    Clock,
    Play,
    Pause,
    Skip,
    Minus,
    Sun,
    Gear,
    Search,
    Chart,
    Restart,
    Next,
}

pub fn small_px(dress: &Dress, ui: &Ui) -> f32 {
    let ppp = ui.ctx().pixels_per_point();
    let pixel = f32::from(dress.look.pixel.clamp(2, 4)) - 1.0;
    (pixel.max(1.0) * ppp).round().max(1.0) / ppp
}

pub fn chunky(painter: &Painter, rect: Rect, px: f32, fill: Color32) {
    painter.rect_filled(rect.shrink2(vec2(px, 0.0)), 0.0, fill);
    let side = vec2(px, rect.height() - 2.0 * px);
    painter.rect_filled(
        Rect::from_min_size(rect.min + vec2(0.0, px), side),
        0.0,
        fill,
    );
    painter.rect_filled(
        Rect::from_min_size(pos2(rect.right() - px, rect.top() + px), side),
        0.0,
        fill,
    );
}

pub fn paint_icon(ui: &Ui, dress: &Dress, icon: Icon, center: Pos2, color: Color32) {
    if dress.smooth {
        smooth::icon(ui.painter(), icon, center, 14.0, color);
        return;
    }
    let frame = match icon {
        Icon::Next => Icon::Play,
        other => other,
    };
    let px = small_px(dress, ui);
    let ppp = ui.ctx().pixels_per_point();
    let at = center - dress.icons.size * px / 2.0;
    let at = pos2((at.x * ppp).round() / ppp, (at.y * ppp).round() / ppp);
    dress
        .icons
        .paint(ui.painter(), frame as u32, at, px, false, color);
}

pub fn icon_size(ui: &Ui, dress: &Dress) -> f32 {
    if dress.smooth {
        return 28.0;
    }
    13.0 * small_px(dress, ui)
}

pub fn icon_at(
    ui: &Ui,
    dress: &Dress,
    icon: Icon,
    center: Pos2,
    color: Color32,
    tip: &str,
) -> Response {
    icon_for(ui, dress, 0, icon, center, color, tip)
}

pub fn icon_for(
    ui: &Ui,
    dress: &Dress,
    owner: u64,
    icon: Icon,
    center: Pos2,
    color: Color32,
    tip: &str,
) -> Response {
    let rect = Rect::from_center_size(center, Vec2::splat(icon_size(ui, dress)));
    let id = ui.scope_id().with(("icon", owner, icon as u32));
    let response = ui
        .interact(rect, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    if response.hovered() {
        let shade = if dress.smooth { 0.12 } else { 0.22 };
        dress.block(
            ui.painter(),
            rect,
            small_px(dress, ui),
            color.gamma_multiply(shade),
        );
    }
    paint_icon(ui, dress, icon, center, color);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tip));
    response.on_hover_text(tip)
}

pub struct Button<'a> {
    pub text: &'a str,
    pub icon: Option<Icon>,
    pub fill: Color32,
    pub ink: Color32,
    pub wide: bool,
}

pub fn button(ui: &mut Ui, dress: &Dress, button: Button) -> Response {
    let px = small_px(dress, ui);
    let font = dress.font(0.95);
    let tall = (font.size + 14.0).round();
    let icon_wide = match button.icon {
        Some(_) if dress.smooth => 22.0,
        Some(_) => 13.0 * px,
        None => 0.0,
    };
    let text_room = if button.wide {
        (ui.available_width() - 20.0 - icon_wide).max(20.0)
    } else {
        420.0
    };
    let galley = one_line(ui, button.text, font, button.ink, text_room);
    let wide = if button.wide {
        ui.available_width()
    } else {
        galley.size().x + 20.0 + icon_wide
    };
    let (rect, response) = ui.allocate_exact_size(vec2(wide, tall), Sense::click());
    if ui.is_rect_visible(rect) {
        let glow = if dress.smooth { 0.08 } else { 0.18 };
        let fill = if response.hovered() {
            button.fill.lerp_to_gamma(button.ink, glow)
        } else {
            button.fill
        };
        dress.block(ui.painter(), rect, px, fill);
        if response.has_focus() {
            let (round, thick) = if dress.smooth {
                (smooth::SOFT, 1.0)
            } else {
                (0, px)
            };
            ui.painter().rect_stroke(
                rect.shrink(px),
                round,
                Stroke::new(thick, button.ink),
                egui::StrokeKind::Inside,
            );
        }
        if let Some(icon) = button.icon {
            let center = pos2(rect.left() + 8.0 + icon_wide / 2.0 - px, rect.center().y);
            paint_icon(ui, dress, icon, center, button.ink);
        }
        let at = pos2(
            rect.left() + 10.0 + icon_wide,
            rect.center().y - galley.size().y / 2.0,
        );
        ui.painter().galley(at, galley, button.ink);
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, button.text));
    response.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn pill(
    ui: &mut Ui,
    dress: &Dress,
    ink: &Ink,
    icon: Option<Icon>,
    text: &str,
    lit: bool,
) -> bool {
    let fill = if lit {
        dress.palette.accent
    } else {
        ink.back.lerp_to_gamma(ink.text, 0.12)
    };
    let ink = if lit { on(fill) } else { ink.text };
    let wide = false;
    button(
        ui,
        dress,
        Button {
            text,
            icon,
            fill,
            ink,
            wide,
        },
    )
    .clicked()
}

pub fn on(fill: Color32) -> Color32 {
    readable(fill, fill, 7.0)
}

pub fn one_line(
    ui: &Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    room: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(room);
    ui.painter().layout_job(job)
}

pub fn label(ui: &mut Ui, dress: &Dress, text: &str, scale: f32, color: Color32) -> Response {
    ui.add(
        egui::Label::new(
            egui::RichText::new(text)
                .font(dress.font(scale))
                .color(color),
        )
        .selectable(false),
    )
}

pub fn drag_window(ui: &Ui, area: Rect, id: &str) -> Response {
    let response = ui.interact(area, Id::unique(id), Sense::click_and_drag());
    if response.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    response
}

pub fn resize_window(ui: &Ui, area: Rect, grip: f32) {
    use egui::viewport::ResizeDirection as Way;
    let corner = Rect::from_min_max(area.max - Vec2::splat(grip * 2.4), area.max);
    let right = Rect::from_min_max(
        pos2(area.right() - grip, area.top() + grip * 2.0),
        pos2(area.right(), corner.top()),
    );
    let left = Rect::from_min_max(
        pos2(area.left(), area.top() + grip * 2.0),
        pos2(area.left() + grip, area.bottom()),
    );
    let bottom = Rect::from_min_max(
        pos2(area.left() + grip, area.bottom() - grip),
        pos2(corner.left(), area.bottom()),
    );
    for (rect, way, cursor) in [
        (right, Way::East, CursorIcon::ResizeHorizontal),
        (left, Way::West, CursorIcon::ResizeHorizontal),
        (bottom, Way::South, CursorIcon::ResizeVertical),
        (corner, Way::SouthEast, CursorIcon::ResizeNwSe),
    ] {
        let response = ui
            .interact(rect, Id::unique(("resize", way as u8)), Sense::drag())
            .on_hover_cursor(cursor);
        if response.drag_started() {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::BeginResize(way));
        }
    }
}

pub fn wear(ui: &mut Ui, dress: &Dress, ink: Color32, paper: Color32) {
    let palette = &dress.palette;
    let style = ui.style_mut();
    let corners = egui::CornerRadius::same(if dress.smooth { smooth::SOFT } else { 0 });
    let visuals = &mut style.visuals;
    visuals.override_text_color = Some(ink);
    visuals.selection.bg_fill = palette.accent.gamma_multiply(0.45);
    visuals.selection.stroke = Stroke::new(1.0, ink);
    visuals.text_cursor.stroke = Stroke::new(2.0, ink);
    visuals.text_edit_bg_color = Some(paper.lerp_to_gamma(ink, 0.08));
    let soft = paper.lerp_to_gamma(ink, if dress.smooth { 0.1 } else { 0.2 });
    for state in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
        &mut visuals.widgets.noninteractive,
    ] {
        state.corner_radius = corners;
        state.bg_fill = soft;
        state.weak_bg_fill = soft;
        state.fg_stroke = Stroke::new(1.0, ink);
        state.bg_stroke = if dress.smooth {
            Stroke::new(1.0, palette.line)
        } else {
            Stroke::NONE
        };
        state.expansion = 0.0;
    }
    visuals.widgets.hovered.bg_fill = paper.lerp_to_gamma(ink, 0.35);
    visuals.widgets.active.bg_fill = palette.accent;
    for font in style.text_styles.values_mut() {
        *font = dress.font(0.95);
    }
    style.spacing.item_spacing = vec2(6.0, 5.0);
}

pub fn tick_box(ui: &mut Ui, dress: &Dress, ink: &Ink, on: &mut bool, name: &str) {
    ui.scope(|ui| {
        let edge = Stroke::new(1.5, ink.back.lerp_to_gamma(ink.text, 0.65));
        let states = &mut ui.style_mut().visuals.widgets;
        (states.inactive.bg_stroke, states.hovered.bg_stroke) = (edge, edge);
        if *on {
            let accent = dress.palette.accent;
            for state in [&mut states.inactive, &mut states.hovered] {
                state.bg_fill = accent;
                state.bg_stroke = Stroke::new(1.5, accent);
                state.fg_stroke = Stroke::new(2.0, self::on(accent));
            }
        }
        let words = egui::RichText::new(name)
            .font(dress.font(1.0))
            .color(ink.text);
        ui.checkbox(on, words);
    });
}

pub fn text_in(
    ui: &Ui,
    dress: &Dress,
    at: Pos2,
    align: Align2,
    text: &str,
    scale: f32,
    color: Color32,
) -> Rect {
    ui.painter().text(at, align, text, dress.font(scale), color)
}
