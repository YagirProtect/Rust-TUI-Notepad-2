use super::c_lua_execution_guard::LuaExecutionGuard;
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

const CHECK_INTERVAL: u64 = 1_000;

/// Nested host calls share a budget instead of resetting their caller's deadline.
#[derive(Default)]
pub(super) struct LuaExecutionBudget {
    depth: Cell<usize>,
    deadline: Cell<Option<Instant>>,
    remaining: Cell<u64>,
    exceeded: Cell<bool>,
}

impl LuaExecutionBudget {
    pub fn install(self: &Rc<Self>, lua: &mlua::Lua) -> mlua::Result<()> {
        let budget = self.clone();
        lua.set_global_hook(
            mlua::HookTriggers::new().every_nth_instruction(CHECK_INTERVAL as u32),
            move |_, _| {
                if budget.depth.get() == 0 {
                    return Ok(mlua::VmState::Continue);
                }
                if budget.exceeded.get()
                    || budget.remaining.get() < CHECK_INTERVAL
                    || budget
                        .deadline
                        .get()
                        .is_some_and(|deadline| Instant::now() >= deadline)
                {
                    budget.exceeded.set(true);
                    return Err(Self::error());
                }
                budget
                    .remaining
                    .set(budget.remaining.get() - CHECK_INTERVAL);
                Ok(mlua::VmState::Continue)
            },
        )
    }
    pub fn enter(self: &Rc<Self>, startup: bool) -> LuaExecutionGuard {
        if self.depth.get() == 0 {
            self.deadline.set(Some(
                Instant::now()
                    + if startup {
                        Duration::from_secs(2)
                    } else {
                        Duration::from_millis(500)
                    },
            ));
            self.remaining
                .set(if startup { 100_000_000 } else { 25_000_000 });
            self.exceeded.set(false);
        }
        self.depth.set(self.depth.get() + 1);
        LuaExecutionGuard {
            budget: self.clone(),
        }
    }
    pub fn check<T>(&self, result: mlua::Result<T>) -> mlua::Result<T> {
        if self.exceeded.get() {
            Err(Self::error())
        } else {
            result
        }
    }
    pub fn leave(&self) {
        self.depth.set(self.depth.get() - 1);
        if self.depth.get() == 0 {
            self.deadline.set(None);
        }
    }
    fn error() -> mlua::Error {
        mlua::Error::RuntimeError("Lua execution budget exceeded".into())
    }
}
