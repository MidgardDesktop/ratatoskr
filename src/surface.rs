//! How big a layer-shell surface is, and where it sits, with room for the
//! shadow around what it draws. Also the one fix both surfaces' styles need
//! where the box meets that shadow ([`without_empty_outline`]).
//!
//! # Why a surface is bigger than its card (teaching note)
//!
//! A layer-shell surface cannot paint outside its own edges, so a surface
//! exactly the size of a card cuts its shadow off. The surface therefore gets
//! a band around the card as wide as the theme's shadow reaches. Its margins
//! shrink by the same amount, so the card stays where it was, and its input
//! region is narrowed to the card (`main.rs`), so the band takes no clicks.
//!
//! All of it is pure arithmetic on the theme: no compositor is needed to test
//! it.

use iced::widget::container;
use midgard::theme::Shadow;
use midgard::{Chrome, Theme};

/// `themed`, a `libmidgard` container style, without a border where the
/// theme's outline for it is fully transparent (`outline_alpha` is zero).
///
/// **A see-through border (teaching note).** `libmidgard` gives a theme with
/// `outline = "none"` a transparent border one hairline wide. The `wgpu`
/// renderer mixes the box's outermost pixel into the border's color, so a
/// transparent one cuts a 1 px hole all round the box, and the desktop shows
/// through it as a pale line. Pass the alpha of the theme's own outline, not
/// of a faded color, so that an outline which is only fading keeps its width.
pub fn without_empty_outline(
    themed: impl Fn(&iced::Theme) -> container::Style,
    outline_alpha: u8,
) -> impl Fn(&iced::Theme) -> container::Style {
    move |iced_theme| {
        let mut style = themed(iced_theme);
        if outline_alpha == 0 {
            style.border.width = 0.0;
        }
        style
    }
}

/// Space on each side of a surface's content, in logical pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Insets {
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
    pub left: u32,
}

/// One surface: its content, the band around it, and its distance from the
/// screen's top and right edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Geometry {
    pub content_width: u32,
    pub content_height: u32,
    pub padding: Insets,
    pub margin_top: i32,
    pub margin_right: i32,
}

impl Geometry {
    /// The surface's own size: the content and the band around it.
    pub fn size(&self) -> (u32, u32) {
        (
            self.content_width + self.padding.left + self.padding.right,
            self.content_height + self.padding.top + self.padding.bottom,
        )
    }

    /// Where the content is on the surface, as `(x, y, width, height)`. This
    /// is the only part that takes the pointer.
    pub fn input_rect(&self) -> (i32, i32, i32, i32) {
        (
            pixels(self.padding.left),
            pixels(self.padding.top),
            pixels(self.content_width),
            pixels(self.content_height),
        )
    }
}

fn pixels(length: u32) -> i32 {
    i32::try_from(length).unwrap_or(i32::MAX)
}

/// How far `shadow` paints beyond each side of the box that casts it.
pub fn shadow_reach(shadow: Option<Shadow>) -> Insets {
    let Some(shadow) = shadow else {
        return Insets::default();
    };
    // Both of iced's renderers draw the box shifted down by `y`, with an edge
    // that fades to nothing `blur` outside it.
    let reach = |length: f32| length.max(0.0).ceil() as u32;
    Insets {
        top: reach(shadow.blur - shadow.y),
        right: reach(shadow.blur),
        bottom: reach(shadow.blur + shadow.y),
        left: reach(shadow.blur),
    }
}

/// The toast stack's surface. Its cards cast the theme's `overlay` shadow.
pub fn toast(theme: &Theme, content_height: u32) -> Geometry {
    place(
        theme,
        theme.sizes.notification_card_width.round() as u32,
        content_height,
        shadow_reach(theme.ground(Chrome::Shell).elevation.overlay.shadow),
    )
}

/// The notification centre's surface. The centre casts the theme's `popover`
/// shadow. `max_height` is the measured limit on the content's height, if the
/// compositor gave one.
pub fn centre(theme: &Theme, content_height: u32, max_height: Option<u32>) -> Geometry {
    let mut reach = shadow_reach(theme.ground(Chrome::Shell).elevation.popover.shadow);
    // `max_height` leaves `shell_edge_gap` below the content. A centre shorter
    // than that leaves more, and the band may use it but not pass the screen.
    if let Some(max) = max_height {
        let edge = theme.sizes.shell_edge_gap.round() as u32;
        let room = edge.saturating_add(max.saturating_sub(content_height));
        reach.bottom = reach.bottom.min(room);
    }
    place(
        theme,
        theme.sizes.notification_centre_width.round() as u32,
        content_height,
        reach,
    )
}

/// Puts content at `sizes.popover_top` and `sizes.shell_edge_gap`, with a band
/// of up to `reach` around it.
///
/// The top and right of the band stop at the screen's edge, so no margin goes
/// below zero. A shadow that reaches further is off the screen there anyway.
fn place(theme: &Theme, content_width: u32, content_height: u32, reach: Insets) -> Geometry {
    let top = theme.sizes.popover_top.round() as u32;
    let edge = theme.sizes.shell_edge_gap.round() as u32;
    let padding = Insets {
        top: reach.top.min(top),
        right: reach.right.min(edge),
        ..reach
    };
    Geometry {
        content_width,
        content_height,
        padding,
        margin_top: pixels(top - padding.top),
        margin_right: pixels(edge - padding.right),
    }
}

#[cfg(test)]
mod tests {
    use midgard::theme::Mode;

    use super::*;

    fn insets(top: u32, right: u32, bottom: u32, left: u32) -> Insets {
        Insets {
            top,
            right,
            bottom,
            left,
        }
    }

    fn themes() -> [Theme; 4] {
        [
            Theme::index(Mode::Light),
            Theme::index(Mode::Dark),
            Theme::classic(Mode::Light),
            Theme::classic(Mode::Dark),
        ]
    }

    #[test]
    fn a_shadow_reaches_its_blur_past_each_side_shifted_by_its_offset() {
        let mut shadow = Theme::classic(Mode::Light).shell.elevation.overlay.shadow;
        if let Some(shadow) = shadow.as_mut() {
            shadow.y = 24.0;
            shadow.blur = 64.0;
        }
        assert_eq!(shadow_reach(shadow), insets(40, 64, 88, 64));
        assert_eq!(shadow_reach(None), Insets::default());
    }

    #[test]
    fn the_toast_surface_has_room_for_the_card_shadow() {
        for (theme, padding, size, margin) in [
            (
                Theme::classic(Mode::Light),
                insets(40, 26, 88, 64),
                (530, 223),
                (32, 0),
            ),
            (
                Theme::classic(Mode::Dark),
                insets(40, 26, 88, 64),
                (530, 223),
                (32, 0),
            ),
            (
                Theme::index(Mode::Light),
                insets(20, 26, 44, 32),
                (498, 159),
                (52, 0),
            ),
            (
                Theme::index(Mode::Dark),
                insets(20, 26, 44, 32),
                (498, 159),
                (52, 0),
            ),
        ] {
            let surface = toast(&theme, 95);
            assert_eq!(surface.padding, padding, "{} {:?}", theme.id, theme.mode);
            assert_eq!(surface.size(), size, "{} {:?}", theme.id, theme.mode);
            assert_eq!(
                (surface.margin_top, surface.margin_right),
                margin,
                "{} {:?}",
                theme.id,
                theme.mode
            );
        }
    }

    #[test]
    fn the_centre_surface_has_room_for_the_popover_shadow() {
        for mode in [Mode::Light, Mode::Dark] {
            let classic = centre(&Theme::classic(mode), 320, Some(982));
            assert_eq!(classic.padding, insets(30, 26, 66, 48));
            assert_eq!(classic.size(), (534, 416));
            assert_eq!((classic.margin_top, classic.margin_right), (42, 0));

            // Index gives popovers an outline and no shadow.
            let index = centre(&Theme::index(mode), 320, Some(982));
            assert_eq!(index.padding, Insets::default());
            assert_eq!(index.size(), (460, 320));
            assert_eq!((index.margin_top, index.margin_right), (72, 26));
        }
    }

    #[test]
    fn a_tall_centre_surface_stops_at_the_bottom_of_the_screen() {
        let theme = Theme::classic(Mode::Light);
        // At the limit there is only `shell_edge_gap` below the content.
        assert_eq!(centre(&theme, 982, Some(982)).padding.bottom, 26);
        assert_eq!(centre(&theme, 962, Some(982)).padding.bottom, 46);
        assert_eq!(centre(&theme, 900, Some(982)).padding.bottom, 66);
        // With no measured limit there is nothing to stop at.
        assert_eq!(centre(&theme, 982, None).padding.bottom, 66);
    }

    #[test]
    fn the_content_stays_72_from_the_top_and_26_from_the_right() {
        for theme in themes() {
            for surface in [toast(&theme, 95), centre(&theme, 320, Some(982))] {
                assert!(surface.margin_top >= 0 && surface.margin_right >= 0);
                assert_eq!(surface.margin_top + pixels(surface.padding.top), 72);
                assert_eq!(surface.margin_right + pixels(surface.padding.right), 26);
            }
        }
    }

    #[test]
    fn only_the_content_takes_the_pointer() {
        let theme = Theme::classic(Mode::Light);
        assert_eq!(toast(&theme, 95).input_rect(), (64, 40, 440, 95));
        assert_eq!(
            centre(&theme, 320, Some(982)).input_rect(),
            (48, 30, 460, 320)
        );
    }
}
