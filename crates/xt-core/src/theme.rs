//! The built-in light and dark themes (CLAUDE.md 5.25, rules THM-2, THM-3).
//!
//! When no object along a part's color chain sets a color, the part uses
//! its theme color: the color of its *role* (a button's backColor is the
//! control face, a field's is the field surface, a card's is the window
//! surface) in light or dark, by the stack's effective appearance.
//!
//! These are the engine's generic defaults, used where the host gives no
//! system colors (the browser for now, the Wii, headless). The values are
//! our own choices, not copied from any operating system's theme. Hosts
//! will be able to supply real system colors per role later (THM-3, step 5).

use crate::ast::ObjKind;

/// What a color is for, independent of which part shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Stacks, backgrounds, and cards: the window surface.
    Window,
    /// Text and lines on the window surface.
    Text,
    /// A button's or scrollbar's face.
    ControlFace,
    ControlText,
    /// A field's surface and text.
    FieldSurface,
    FieldText,
    /// Selected text, the hilited state.
    Selection,
    Border,
    /// The lit and the shaded edge of a 3-D border.
    BevelLight,
    BevelDark,
    Shadow,
    FocusRing,
}

impl Role {
    /// The role's name, as the dictionary and future host APIs spell it.
    pub fn name(self) -> &'static str {
        match self {
            Role::Window => "window",
            Role::Text => "text",
            Role::ControlFace => "controlFace",
            Role::ControlText => "controlText",
            Role::FieldSurface => "fieldSurface",
            Role::FieldText => "fieldText",
            Role::Selection => "selection",
            Role::Border => "border",
            Role::BevelLight => "bevelLight",
            Role::BevelDark => "bevelDark",
            Role::Shadow => "shadow",
            Role::FocusRing => "focusRing",
        }
    }
}

/// Every role, in a fixed order.
pub const ROLES: [Role; 12] = [
    Role::Window,
    Role::Text,
    Role::ControlFace,
    Role::ControlText,
    Role::FieldSurface,
    Role::FieldText,
    Role::Selection,
    Role::Border,
    Role::BevelLight,
    Role::BevelDark,
    Role::Shadow,
    Role::FocusRing,
];

/// The look to draw with (THM-3): whether the system is dark, and the
/// color of every role in light and in dark, taken from the host's system
/// colors where it has them and from the built-in theme where it doesn't.
#[derive(Clone, PartialEq)]
pub struct Look {
    pub system_dark: bool,
    /// By role, in `ROLES` order: [light, dark], as `#RRGGBB[AA]`.
    colors: Vec<[String; 2]>,
}

impl Look {
    /// The built-in theme only.
    pub fn builtin(system_dark: bool) -> Self {
        Self::new(system_dark, |_, _| None)
    }

    /// The host's colors where `system` gives a valid one (by role name and
    /// dark or not), the built-in theme elsewhere. A color the host gives
    /// that can't be read is ignored.
    pub fn new(system_dark: bool, mut system: impl FnMut(&str, bool) -> Option<String>) -> Self {
        let mut pick = |role: Role, dark: bool| {
            system(role.name(), dark)
                .and_then(|text| crate::color::parse(&text).ok().flatten())
                .map(|c| c.to_hex())
                .unwrap_or_else(|| default_color(role, dark).to_string())
        };
        let colors = ROLES
            .iter()
            .map(|&r| [pick(r, false), pick(r, true)])
            .collect();
        Look {
            system_dark,
            colors,
        }
    }

    /// A role's color in light or dark.
    pub fn color(&self, role: Role, dark: bool) -> &str {
        let i = ROLES.iter().position(|&r| r == role).unwrap_or(0);
        &self.colors[i][usize::from(dark)]
    }
}

/// The role a kind's color property plays (THM-2). `prop` is a canonical,
/// lowercase color name (`forecolor`, `backcolor`, ...).
pub fn role_for(kind: ObjKind, prop: &str) -> Role {
    let control = matches!(kind, ObjKind::Button | ObjKind::Scrollbar);
    let field = kind == ObjKind::Field;
    match prop {
        "forecolor" if control => Role::ControlText,
        "forecolor" if field => Role::FieldText,
        "forecolor" => Role::Text,
        "backcolor" if control => Role::ControlFace,
        "backcolor" if field => Role::FieldSurface,
        "backcolor" => Role::Window,
        "hilitecolor" => Role::Selection,
        "topcolor" => Role::BevelLight,
        "bottomcolor" => Role::BevelDark,
        "shadowcolor" => Role::Shadow,
        "focuscolor" => Role::FocusRing,
        _ => Role::Border,
    }
}

/// The engine's generic color for a role, as `#RRGGBB` or `#RRGGBBAA`.
pub fn default_color(role: Role, dark: bool) -> &'static str {
    let (light, night) = match role {
        Role::Window => ("#FFFFFF", "#1E1E20"),
        Role::Text => ("#1D1D1F", "#ECECF0"),
        Role::ControlFace => ("#F0F0F2", "#3A3A3E"),
        Role::ControlText => ("#1D1D1F", "#ECECF0"),
        Role::FieldSurface => ("#FFFFFF", "#2A2A2D"),
        Role::FieldText => ("#1D1D1F", "#ECECF0"),
        Role::Selection => ("#B3D1FF", "#3D5A8A"),
        Role::Border => ("#C4C4CA", "#4A4A50"),
        Role::BevelLight => ("#FFFFFF", "#55555A"),
        Role::BevelDark => ("#9A9AA0", "#141416"),
        Role::Shadow => ("#00000033", "#00000080"),
        Role::FocusRing => ("#3B7DDD", "#6EA0FF"),
    };
    if dark {
        night
    } else {
        light
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color;

    #[test]
    fn every_default_is_a_color_and_dark_differs_from_light() {
        for role in ROLES {
            for dark in [false, true] {
                assert!(
                    color::parse(default_color(role, dark)).unwrap().is_some(),
                    "{}",
                    role.name()
                );
            }
            assert_ne!(
                default_color(role, false),
                default_color(role, true),
                "{}",
                role.name()
            );
        }
    }

    #[test]
    fn a_look_takes_the_host_s_colors_and_fills_in_the_rest() {
        let look = Look::new(false, |role, dark| match (role, dark) {
            ("window", false) => Some("ivory".into()),
            ("text", true) => Some("not a color".into()),
            _ => None,
        });
        assert_eq!(look.color(Role::Window, false), "#FFFFEE");
        assert_eq!(
            look.color(Role::Window, true),
            default_color(Role::Window, true)
        );
        // An unreadable host color is ignored.
        assert_eq!(
            look.color(Role::Text, true),
            default_color(Role::Text, true)
        );
    }

    #[test]
    fn text_contrasts_with_its_surface() {
        // Relative luminance, roughly: text and surface must be far apart.
        let lum = |hex: &str| {
            let c = color::parse(hex).unwrap().unwrap();
            0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
        };
        for dark in [false, true] {
            for (text, surface) in [
                (Role::Text, Role::Window),
                (Role::ControlText, Role::ControlFace),
                (Role::FieldText, Role::FieldSurface),
            ] {
                let gap =
                    (lum(default_color(text, dark)) - lum(default_color(surface, dark))).abs();
                assert!(
                    gap > 0.6,
                    "{} on {} ({dark}): {gap}",
                    text.name(),
                    surface.name()
                );
            }
        }
    }
}
