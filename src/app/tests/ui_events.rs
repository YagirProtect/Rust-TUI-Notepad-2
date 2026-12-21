use std::sync::mpsc::Receiver;

use crate::contracts::{UiCommand, UiContent, UiEvent, UiNodeId};
use crate::tui::ui_tree::c_ui_tree::UiTree;
use crate::tui::ui_tree::e_ui_tree_error::UiTreeError;

// Test callback for the click -> event -> next-frame update chain.
pub(super) fn process_ui_events(
    tree: &mut UiTree,
    receiver: &Receiver<UiEvent>,
) -> Result<bool, UiTreeError> {
    let mut changed = false;

    while let Ok(event) = receiver.try_recv() {
        let text = match event {
            UiEvent::InputFocusChanged { .. } => continue,
            UiEvent::InputKey { .. } => return Ok(false),
            UiEvent::Pointer { .. } => return Ok(false),
            UiEvent::ActionInvoked { action, .. } if action == "settings.open" => {
                "Кнопка «Настройки» нажата.\n\nРаздел настроек пока не реализован.".to_owned()
            }
            UiEvent::ActionInvoked { .. } => continue,
            UiEvent::ScrollRequested { .. } => continue,
            UiEvent::CommandRejected { reason, .. } => {
                format!("Ошибка интерфейса: {reason}")
            }
        };

        tree.apply(UiCommand::SetContent {
            id: UiNodeId(4),
            content: UiContent::Text { text, wrap: true },
        })?;
        changed = true;
    }

    Ok(changed)
}
