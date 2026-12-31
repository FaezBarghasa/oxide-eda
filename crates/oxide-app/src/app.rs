//! Main Iced application — module root, update loop, view tree.

use iced::{Task, Theme};
use oxide_types::coord::Unit;
use oxide_types::theme::ThemeId;

pub use crate::canvas::CanvasEvent;
pub use crate::dock::PanelPosition;
pub use crate::menu_bar::{self, MenuMessage};
use crate::status_bar;
use crate::tab_bar::{self, TabMessage};
pub use crate::app::contracts::ToolMessage;

mod actions;
pub mod autosave;
mod bootstrap;
pub mod command;
pub mod command_palette;
pub mod contracts;
mod dir_listing;
pub(crate) mod dispatch;
mod documents;
pub(crate) mod handlers;
mod helpers;
mod load_gateway;
mod mutation_gateway;
mod pcb_dirty_adapter;
pub(crate) mod project_sheets;
mod runtime;
mod selection_request;
mod state;
pub(crate) mod view;

pub use contracts::{
    AnnotateMsg, AppQuitConfirmState, BomPreviewMsg, CommandPaletteMsg, ContextAction,
    ContextMenuMsg, ContextMenuState, ContextSubmenu, DragTarget, EditMsg, EnableVersionControlMsg,
    EnableVersionControlState, ErcMsg, ExportMsg, FileMsg, FilePickerMsg, FilePickerState,
    FindSimilarDialog, FindSimilarFacet, FindSimilarMsg, GridPickerState, GridPropertiesMsg,
    GridPropertiesState, Message, MoveSelectionMsg, NetColorMsg, OverlayMsg, ParameterManagerMsg,
    PreferencesMsg, PrintPreviewMsg, ProjectCloseChoice, ProjectCloseConfirmState, ProjectMsg,
    ProjectOptionsState, ProjectTreeAction, ProjectTreeContextMenuState, RemoveChoice,
    RemoveDialogState, RemoveMsg, RenameDialogState, RenameMsg, SelectionFilterCustomState,
    SelectionFilterMsg, StatusBarRequest, TabContextAction, TabContextMenuState, TextEditMsg,
    TextEditState, TrackItem, UiMsg, VersionControlScope, WindowMsg,
};
pub use documents::{
    ComponentEditorTab, DrawMode, FootprintEditorState, GraphicFillPicker, LocalColorPicker,
    LocalColorSlot, NudgeDirection, SchematicTabSession, SymbolEditorState, TabDocument, TabInfo,
    TabKind, Tool,
};
pub use state::{
    AlignAxisOp, AlignDialogState, DocumentState, InteractionState, KeymapRecorderState,
    LoadedProject, ModalId, Oxide, ProjectId, UiState, WindowKind,
};

// Re-exported so modal dialogs outside `state` can reference the type.
pub use state::AnnotateOrder;
// J4 — selection requests are part of the app's testable message surface.
pub use selection_request::SelectionRequest;

impl Oxide {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        self.dispatch_update(message)
    }
}
