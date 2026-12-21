pub(super) struct LayoutSubscription {
    pub callback: mlua::RegistryKey,
    pub last: Option<crate::contracts::UiLayoutSnapshot>,
}
