//! ProjectReleaser Stage-Gate Panel (ERC/DRC Gate -> OutJob -> Package Release).

use iced::widget::{Column, row, text};
use iced::{Element, Length};
use oxide_types::project_releaser::ProjectReleaser;

use super::context::PanelContext;
use super::messages::PanelMsg;
use super::widgets::{section_title, separator};
use crate::styles::dna;

pub fn view_project_releaser<'a>(
    ctx: &'a PanelContext,
    releaser: &ProjectReleaser,
) -> Element<'a, PanelMsg> {
    let mut col = Column::new().spacing(4).padding(6).width(Length::Fill);
    col = col.push(section_title("Project Releaser", &ctx.tokens));
    col = col.push(separator(&ctx.tokens));
    col = col.push(
        text(format!("Release Tag: {}", releaser.version_tag))
            .size(10)
            .color(dna::TEXT_MUTED_AA),
    );

    for gate in releaser.run_gates() {
        let status_color = if gate.passed {
            dna::STATUS_PASS
        } else {
            dna::STATUS_WARN
        };
        let badge = if gate.passed { "PASS" } else { "BLOCK" };
        col = col.push(
            row![
                text(format!("[{badge}]")).size(9).color(status_color),
                text(format!("{:?}: {}", gate.stage, gate.message))
                    .size(10)
                    .color(dna::TEXT_PRIMARY),
            ]
            .spacing(6)
            .align_y(iced::Alignment::Center),
        );
    }

    col.into()
}
