use super::c_lua_execution_budget::LuaExecutionBudget;
use std::rc::Rc;

#[must_use = "keep the guard alive while Lua executes"]
pub(super) struct LuaExecutionGuard {
    pub budget: Rc<LuaExecutionBudget>,
}
impl Drop for LuaExecutionGuard {
    fn drop(&mut self) {
        self.budget.leave();
    }
}
