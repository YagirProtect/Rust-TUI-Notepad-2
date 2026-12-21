use std::cell::Cell;
use std::rc::Rc;

use crate::contracts::UiNodeId;

// Each nested call keeps its previous parent on the Rust stack.
// Drop restores context after both errors and stack unwinding.
#[must_use = "keep the scope alive while creating child controls"]
pub(super) struct ParentScope {
    current: Rc<Cell<Option<UiNodeId>>>,
    previous: Option<UiNodeId>,
}

impl ParentScope {
    pub(super) fn enter(current: Rc<Cell<Option<UiNodeId>>>, id: UiNodeId) -> Self {
        let previous = current.replace(Some(id));
        Self { current, previous }
    }
}

impl Drop for ParentScope {
    fn drop(&mut self) {
        self.current.set(self.previous);
    }
}
