use iced::Task;

use super::super::*;

mod eco;
mod editing;
pub(crate) mod export;
mod file_commands;
mod panel_commands;
mod placement;
mod route;
mod route_optimize;
mod view_commands;

impl Oxide {
    pub(crate) fn handle_menu_message(&mut self, msg: MenuMessage) -> Task<Message> {
        if let Some(task) = self.handle_menu_file_command(&msg) {
            return task;
        }
        if let Some(task) = self.handle_menu_view_command(&msg) {
            return task;
        }
        if let Some(task) = self.handle_menu_panel_command(&msg) {
            return task;
        }
        if let Some(task) = self.handle_menu_editing_command(&msg) {
            return task;
        }
        if let Some(task) = self.handle_menu_placement_command(&msg) {
            return task;
        }
        if let Some(task) = self.handle_menu_route_command(&msg) {
            return task;
        }

        Task::none()
    }
}
