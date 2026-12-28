//! Compact corner ViewCube for the 3D PCB viewport (`Top` / `Bot` / `Iso` / `Flip`).
//!
//! Replaces the loud cyan `3D Layout View` / `Fly-through` overlay box with
//! a quiet Altium-style corner navigation cluster.

use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};

use super::*;

/// Discrete camera orientation presets exposed by the 3D ViewCube.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Camera3dPreset {
    Top,
    Bottom,
    Iso,
    Flip,
}

/// Returns `(yaw_rad, pitch_rad)` for a preset, or flips the current pitch
/// across the board plane for [`Camera3dPreset::Flip`].
pub(crate) fn preset_angles(preset: Camera3dPreset, cur_yaw: f32, cur_pitch: f32) -> (f32, f32) {
    match preset {
        Camera3dPreset::Top => (0.0, 1.54),
        Camera3dPreset::Bottom => (std::f32::consts::PI, -1.54),
        Camera3dPreset::Iso => (std::f32::consts::FRAC_PI_4, 0.615),
        Camera3dPreset::Flip => {
            let flipped = if cur_pitch >= 0.0 {
                -cur_pitch.abs().max(0.615)
            } else {
                cur_pitch.abs().max(0.615)
            };
            (cur_yaw + std::f32::consts::PI, flipped)
        }
    }
}

impl Oxide {
    /// Compact top-right corner ViewCube (`Top`, `Bot`, `Iso`, `Flip`) + subtle
    /// `Fly` toggle for the 3D PCB viewport.
    pub(super) fn view_3d_view_cube(
        &self,
        tokens: &oxide_types::theme::ThemeTokens,
    ) -> Element<'_, Message> {
        let bg = crate::styles::ti(tokens.panel_bg);
        let border = crate::styles::ti(tokens.border);
        let text_c = crate::styles::ti(tokens.text);
        let muted_c = crate::styles::ti(tokens.text_secondary);
        let accent_c = crate::styles::ti(tokens.accent);
        let hover_bg = crate::styles::ti(tokens.hover);
        let fly_on = self.ui_state.flythrough;

        let cube_btn =
            |label: &'static str, msg: Message, active: bool| -> Element<'static, Message> {
                button(
                    text(label)
                        .size(10)
                        .color(if active { accent_c } else { text_c }),
                )
                .padding([3, 7])
                .on_press(msg)
                .style(move |_: &iced::Theme, status: button::Status| {
                    let hovered =
                        matches!(status, button::Status::Hovered | button::Status::Pressed);
                    button::Style {
                        background: Some(Background::Color(if hovered {
                            hover_bg
                        } else {
                            Color { a: 0.72, ..bg }
                        })),
                        text_color: if active || hovered { text_c } else { muted_c },
                        border: Border {
                            width: 1.0,
                            radius: 2.0.into(),
                            color: if active { accent_c } else { border },
                        },
                        ..Default::default()
                    }
                })
                .into()
            };

        let card = container(
            column![
                row![
                    cube_btn(
                        "Top",
                        Message::Ui(UiMsg::SetCamera3dPreset(Camera3dPreset::Top)),
                        false,
                    ),
                    cube_btn(
                        "Bot",
                        Message::Ui(UiMsg::SetCamera3dPreset(Camera3dPreset::Bottom)),
                        false,
                    ),
                ]
                .spacing(3),
                row![
                    cube_btn(
                        "Iso",
                        Message::Ui(UiMsg::SetCamera3dPreset(Camera3dPreset::Iso)),
                        false,
                    ),
                    cube_btn(
                        "Flip",
                        Message::Ui(UiMsg::SetCamera3dPreset(Camera3dPreset::Flip)),
                        false,
                    ),
                ]
                .spacing(3),
                row![
                    cube_btn(
                        if fly_on { "Fly ●" } else { "Fly" },
                        Message::Ui(UiMsg::ToggleFlythrough),
                        fly_on,
                    ),
                    text("2D/3D: 2 / 3").size(9).color(muted_c),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            ]
            .spacing(3),
        )
        .padding([6, 8])
        .style(move |_: &iced::Theme| container::Style {
            background: Some(Background::Color(Color { a: 0.88, ..bg })),
            border: Border {
                width: 1.0,
                radius: 4.0.into(),
                color: border,
            },
            ..Default::default()
        });

        container(card)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::End)
            .align_y(Alignment::Start)
            .padding(Padding {
                top: 12.0,
                right: 12.0,
                bottom: 0.0,
                left: 0.0,
            })
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_angles_top_bottom_iso_flip() {
        let (ty, tp) = preset_angles(Camera3dPreset::Top, 0.0, 0.5);
        assert!(tp > 1.4);
        assert_eq!(ty, 0.0);

        let (_by, bp) = preset_angles(Camera3dPreset::Bottom, 0.0, 0.5);
        assert!(bp < -1.4);

        let (iy, ip) = preset_angles(Camera3dPreset::Iso, 0.0, 0.0);
        assert!((iy - std::f32::consts::FRAC_PI_4).abs() < 1e-4);
        assert!((ip - 0.615).abs() < 1e-4);

        let (fy, fp) = preset_angles(Camera3dPreset::Flip, 0.2, 0.8);
        assert!(fp < 0.0);
        assert!((fy - (0.2 + std::f32::consts::PI)).abs() < 1e-4);
    }
}
