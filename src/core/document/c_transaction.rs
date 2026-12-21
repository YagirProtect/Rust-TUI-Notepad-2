use crate::core::document::e_edit_action::EEditAction;

#[derive(Clone, Eq, PartialEq)]
#[must_use = "a transaction must be applied to a document to perform its edits"]
pub struct Transaction {
    actions: Vec<EEditAction>,
}

impl Transaction {
    pub fn new(actions: &[EEditAction]) -> Self {
        Self {
            actions: actions.to_vec(),
        }
    }
}

impl From<Vec<EEditAction>> for Transaction {
    fn from(actions: Vec<EEditAction>) -> Self {
        Self { actions }
    }
}

impl IntoIterator for Transaction {
    type Item = EEditAction;
    type IntoIter = std::vec::IntoIter<EEditAction>;

    fn into_iter(self) -> Self::IntoIter {
        self.actions.into_iter()
    }
}
