use std::rc::Rc;
use std::time::{Duration, Instant};

use super::{LuaBridge, LuaTimer};

impl LuaBridge {
    pub(super) fn register_timer_api(&self, editor: &mlua::Table) -> mlua::Result<()> {
        let timers = Rc::clone(&self.timers);
        let started_at = self.started_at;

        editor.set(
            "after",
            self.lua
                .create_function(move |lua, (delay_ms, callback): (i64, mlua::Function)| {
                    let delay_ms = u64::try_from(delay_ms).map_err(|_| {
                        mlua::Error::external("Задержка не может быть отрицательной")
                    })?;
                    let deadline = Instant::now()
                        .checked_add(Duration::from_millis(delay_ms))
                        .ok_or_else(|| mlua::Error::external("Слишком большая задержка"))?;
                    // RegistryKey retains the Lua callback without an ownership cycle through a Lua handle.
                    let callback = lua.create_registry_value(callback)?;
                    timers.borrow_mut().push(LuaTimer { deadline, callback });
                    Ok(())
                })?,
        )?;

        editor.set(
            "now_ms",
            self.lua
                .create_function(move |_, ()| Ok(started_at.elapsed().as_millis() as u64))?,
        )?;
        Ok(())
    }

    pub(crate) fn poll_timeout(&self, now: Instant, maximum: Duration) -> Duration {
        self.timers
            .borrow()
            .iter()
            .map(|timer| timer.deadline.saturating_duration_since(now))
            .min()
            .unwrap_or(maximum)
            .min(maximum)
    }

    pub(crate) fn tick(&mut self, now: Instant) -> mlua::Result<()> {
        // Release the borrow before Lua runs; the callback may schedule another timer.
        let scheduled = std::mem::take(&mut *self.timers.borrow_mut());
        let (mut due, pending): (Vec<_>, Vec<_>) = scheduled
            .into_iter()
            .partition(|timer| timer.deadline <= now);
        *self.timers.borrow_mut() = pending;
        due.sort_by_key(|timer| timer.deadline);

        let mut first_error = None;
        for timer in due {
            let result = (|| {
                let callback: mlua::Function = self.lua.registry_value(&timer.callback)?;
                self.lua.remove_registry_value(timer.callback)?;
                self.call_callback(callback)
            })();
            if let Err(error) = result {
                let _ = yaglog::Logger::log_error_with("Lua timer callback", &error);
                if first_error.is_none() {
                    first_error = Some(error);
                }
            }
        }
        // Return the error to the caller after processing the remaining timers.
        match first_error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}
