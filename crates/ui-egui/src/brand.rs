//! The header's logo, in the style chosen in Settings > Appearance.
//!
//! Atelier Gate: the Gate mark (`assets/app-icon/artcraft-launcher.svg`, the hidden sun behind a
//! gate) and the Atelier name. Upstream paints ArtCraft's wordmark and "A" mark here, which are
//! ArtCraft trademarks and not part of this repository. The styles and their stored names stay
//! upstream's, so a theme saved by either launcher reads in the other.

use egui::{Align2, Color32, FontId, Rect, Ui, Vec2, vec2};
use serde::{Deserialize, Serialize};

use crate::theme::Tokens;

/// How the logo is drawn in the header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogoStyle {
    /// The mark and the name in a quiet ink.
    Wordmark,
    /// The mark and the name in the accent colour.
    AccentWordmark,
    /// The mark alone.
    Mark,
    /// The mark alone on a panel-coloured tile.
    AccentMark,
    /// The mark on an accent tile.
    Tile,
    /// The mark and the name in the strong ink. Default, including unknown future styles.
    #[default]
    #[serde(other)]
    AccentA,
}

impl LogoStyle {
    pub const ALL: [Self; 6] = [Self::AccentA, Self::Wordmark, Self::AccentWordmark, Self::Mark, Self::AccentMark, Self::Tile];

    pub fn label(self) -> &'static str {
        match self {
            Self::AccentA => tl!("Mark and name"),
            Self::Wordmark => tl!("Mark and quiet name"),
            Self::AccentWordmark => tl!("Mark and accent name"),
            Self::Mark => tl!("Mark"),
            Self::AccentMark => tl!("Mark on a panel"),
            Self::Tile => tl!("Mark on accent"),
        }
    }

    fn has_letters(self) -> bool {
        matches!(self, Self::Wordmark | Self::AccentA | Self::AccentWordmark)
    }
}

/// The name beside the mark.
const NAME: &str = "Atelier";
/// The mark's side beside the name, the gap after it, the room the name takes and its size.
const ROW_MARK: f32 = 22.0;
const GAP: f32 = 10.0;
const NAME_W: f32 = 64.0;
const NAME_SIZE: f32 = 17.0;
/// The side of the square the mark alone is drawn in.
pub(crate) const MARK: f32 = 28.0;
/// The share of a tile's side that the mark takes.
const TILE_MARK: f32 = 0.8;

/// The room `style` takes. `compact` is the narrow header, where every style is the mark alone.
pub(crate) fn size(style: LogoStyle, compact: bool) -> Vec2 {
    if style.has_letters() && !compact { vec2(ROW_MARK + GAP + NAME_W, ROW_MARK) } else { Vec2::splat(MARK) }
}

/// Paints `style` into `rect`, which is [`size`] for the same `style` and `compact`.
pub(crate) fn paint(ui: &Ui, style: LogoStyle, compact: bool, rect: Rect, t: &Tokens) {
    let mark = || egui::Image::new(crate::icons::gate_mark()).alt_text("Atelier Gate");
    if style.has_letters() && !compact {
        let side = rect.height().min(ROW_MARK);
        let mark_rect = Rect::from_min_size(egui::pos2(rect.left(), rect.center().y - side / 2.0), Vec2::splat(side));
        mark().paint_at(ui, mark_rect);
        let ink: Color32 = match style {
            LogoStyle::Wordmark => t.muted,
            LogoStyle::AccentWordmark => t.accent,
            _ => t.ink_strong,
        };
        ui.painter().text(
            egui::pos2(mark_rect.right() + GAP, rect.center().y),
            Align2::LEFT_CENTER,
            NAME,
            FontId::new(NAME_SIZE, crate::theme::display()),
            ink,
        );
        return;
    }
    let mut room = rect;
    match style {
        LogoStyle::Tile => {
            ui.painter().rect_filled(rect, (rect.width() * 0.21).round(), t.accent);
            room = Rect::from_center_size(rect.center(), rect.size() * TILE_MARK);
        }
        LogoStyle::AccentMark => {
            ui.painter().rect_filled(rect, (rect.width() * 0.21).round(), t.sunken);
            room = Rect::from_center_size(rect.center(), rect.size() * TILE_MARK);
        }
        _ => {}
    }
    mark().paint_at(ui, room);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_narrow_header_draws_every_style_as_a_square_no_wider_than_the_wordmark() {
        let wordmark = size(LogoStyle::Wordmark, false);
        for style in LogoStyle::ALL {
            let narrow = size(style, true);
            assert!((narrow.x - narrow.y).abs() < f32::EPSILON && narrow.x < wordmark.x, "{style:?}");
            assert!(size(style, false).x <= wordmark.x, "{style:?}");
        }
    }
}
