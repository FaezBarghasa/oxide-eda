//! Resize-handle view helper extracted from `view/chrome.rs` (ADR-0001).

use super::*;

impl Oxide {
    pub(super) fn view_resize_handle(
        &self,
        target: DragTarget,
        visible: bool,
        horizontal: bool,
    ) -> Element<'_, Message> {
        let size = if visible { 5.0 } else { 0.0 };
        let (w, h) = if horizontal {
            (Length::Fixed(size), Length::Fill)
        } else {
            (Length::Fill, Length::Fixed(size))
        };
        let tokens = &self.document_state.panel_ctx.tokens;
        let handle_container = container(iced::widget::Space::new())
            .width(w)
            .height(h)
            .style(crate::styles::resize_handle(tokens));
        let interaction = if horizontal {
            iced::mouse::Interaction::ResizingHorizontally
        } else {
            iced::mouse::Interaction::ResizingVertically
        };
        iced::widget::mouse_area(handle_container)
            .interaction(interaction)
            .on_press(Message::Ui(UiMsg::DragStart(target)))
            .into()
    }
}
