use std::time::Instant;

pub(super) struct LuaTimer {
    pub(super) deadline: Instant,
    pub(super) callback: mlua::RegistryKey,
}
