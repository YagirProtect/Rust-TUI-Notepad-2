# Popup and modal interaction

`PopupInput` owns routing and cancellation of popup/dialog input; panels/backdrops belong to
the UiTree. Modal input capture prevents clicks and keyboard input from reaching obscured editors.
Ordinary popups remain below dialog layers regardless of sibling z-index.

Window dragging is isolated in `c_dialog_drag.rs`; field routing lives in `text_fields.rs`.
Escape/outside-close paths deliver cancellation while callbacks still exist, then synchronize
removed nodes. Programmatic removal does not synthesize a user cancel callback. Nested modal
focus is restored by the dialog/tree contract rather than by leaking focus into an editor.

Reusable compositions live in `lua/ui`: Window adds framing/title/drag handles, MessageBox adds
text/button policy, and InputBox adds a field/result workflow. Rust handles generic interaction;
feature plugins do not need to know these internal types. See [plugin UI guide](../../../docs/plugins/ui.md).
