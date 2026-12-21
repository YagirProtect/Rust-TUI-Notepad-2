"""Generate the public Lua reference from IDE contracts and reviewed call examples."""

import argparse
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
ALIASES = {
    "Documents": "editor.documents", "Config": "editor.config", "Prefs": "editor.prefs",
    "Plugins": "editor.plugins", "Application": "editor.app", "SyntaxPlugin": "syntax",
    "DefaultPlugin": "host", "DocumentTabs": "documents",
    "TextInput": "input", "Checkbox": "checkbox", "GeneratedEditor": "output",
    "StatusItem": "item", "StatusBar": "bar", "Tabs": "tabs", "HostedTab": "tab",
}

# These are call examples, not a standalone program. Retained IDs, snapshots and objects
# are introduced in the linked walkthroughs; examples never manufacture opaque IDs.
EXAMPLES = {
    "editor.text_input": 'local input = editor.text_input({value = "Draft"}, function(value)\n    return value ~= ""\nend)',
    "editor.on_editor_input": 'editor.on_editor_input(owner, function(input)\n    if input.kind == "text" and input.text == "(" then\n        return {edits = {{start = input.selection_start, ["end"] = input.selection_end, text = "()"}},\n            anchor = input.selection_start + 1, head = input.selection_start + 1}\n    end\nend)',
    "Documents.watch": 'editor.documents.watch(owner, function(event)\n    if event.kind == "closed" then return end\n    -- Track event.document_id and event.version.\nend)',
    "Documents.read": 'editor.documents.read(owner, document_id, function(snapshot, error)\n    if snapshot then editor.set_text(label, snapshot.text) end\nend)',
    "Documents.find": 'editor.documents.find(owner, document_id, "TODO", true, function(result, error)\n    if result then editor.set_text(label, tostring(#result.matches)) end\nend)',
    "Documents.replace": 'editor.documents.replace({owner=owner, view=state.view, document_id=state.document_id,\n    version=state.version, query="TODO", replacement="DONE", match_case=true}, function(result, error)\n    -- Handle success or a stale/closed/read-only error.\nend)',
    "editor.word_range": 'local start, finish = editor.word_range("hello world", 2)',
    "editor.set_selection": 'editor.set_selection({owner=owner, view=state.view, document_id=state.document_id,\n    version=state.version, anchor=state.anchor, head=state.position})',
    "editor.find_dialog": 'local search = editor.find_dialog({view=state.view, document_id=state.document_id,\n    version=state.version, position=state.position, anchor=state.anchor, query="TODO"})',
    "editor.replace_dialog": 'local search = editor.replace_dialog({view=state.view, document_id=state.document_id,\n    version=state.version, position=state.position, anchor=state.anchor, query="TODO", replacement="DONE"})',
    "editor.set_text_decorations": 'editor.set_text_decorations(owner, snapshot.document_id, snapshot.version, {\n    {start=0, ["end"]=1, foreground={r=255,g=180,b=90}},\n}) -- requires a nonempty snapshot',
    "SyntaxPlugin.set_language": 'syntax.set_language(document_id, "cs")',
    "SyntaxPlugin.get_language": 'local language, manual = syntax.get_language(document_id)',
    "SyntaxPlugin.get_analysis": 'local analysis = syntax.get_analysis(document_id) -- nil until current analysis is ready',
    "editor.on_editor_state": 'editor.on_editor_state(owner, function(state)\n    if state then editor.set_text(label, "Line " .. state.line) end\nend)',
    "editor.status_bar": 'local bar = editor.status_bar({region="bottom"})',
    "Config.get": 'local settings = editor.config.get()',
    "Config.save": 'local settings = editor.config.get()\nsettings.editor.line_numbers = true\neditor.config.save(settings)',
    "Prefs.get": 'local enabled = editor.prefs.get("my_plugin.enabled", true)',
    "Prefs.set": 'editor.prefs.set("my_plugin.enabled", false)',
    "Prefs.has": 'local customized = editor.prefs.has("my_plugin.enabled")',
    "Prefs.delete": 'local removed = editor.prefs.delete("my_plugin.enabled")',
    "Plugins.list": 'local plugins = editor.plugins.list()',
    "Plugins.set_enabled": 'local restart_required = editor.plugins.set_enabled("my_plugin", true)',
    "Plugins.move": 'local changed = editor.plugins.move("my_plugin", 2)',
    "Plugins.settings": 'local settings = editor.plugins.settings("my_plugin", true)',
    "Plugins.set_setting": 'editor.plugins.set_setting("my_plugin", "enabled", true)',
    "Plugins.reset_setting": 'editor.plugins.reset_setting("my_plugin", "enabled")',
    "Plugins.register_settings": 'editor.plugins.register_settings("my_plugin", function(plugin)\n    return editor.window({title=plugin.name .. " settings"}, function()\n        editor.create_text("Custom controls")\n    end)\nend)',
    "Plugins.export": 'editor.plugins.export("my_plugin", {answer=function() return 42 end})',
    "Plugins.require": 'local host = editor.plugins.require("default")',
    "editor.checkbox": 'local checkbox = editor.checkbox({text="Enabled", checked=true}, function(value)\n    editor.prefs.set("my_plugin.enabled", value)\nend)',
    "editor.create_text": 'local label = editor.create_text("Hello", {region="top", style={bold=true}})',
    "editor.create_editor": 'local view = editor.create_editor({region="center", width="fill", height="fill"})',
    "editor.create_generated_editor": 'local output = editor.create_generated_editor({region="center"})',
    "editor.set_generated_text": 'editor.set_generated_text(output.view, "Latest output", nil, function(status, error) end)',
    "editor.set_line_numbers": 'editor.set_line_numbers(view, true)',
    "editor.create_scrollbar": 'local scrollbar = editor.create_scrollbar({target=view, orientation="vertical", auto_hide=true})',
    "editor.row": 'local row = editor.row({height=1, gap=1}, function()\n    editor.create_text("Left", {width=12})\n    editor.create_text("Right", {width=12})\nend)',
    "editor.column": 'local panel = editor.column({height="auto", gap=1}, function()\n    editor.create_text("First")\n    editor.create_text("Second")\nend)',
    "editor.create_button": 'local button = editor.create_button({width=16}, function()\n    editor.set_text(label, "Clicked")\nend)\neditor.create_text("Run", {parent=button})',
    "editor.masked_row": 'local strip = editor.masked_row({width="fill", height=1}, function()\n    editor.create_text("Clipped content", {width=60})\nend)',
    "editor.move_child": 'editor.move_child(child, 1)',
    "editor.on_pointer": 'editor.on_pointer(button, function(event)\n    if event.kind == "middle_click" then editor.set_text(label, "Middle click") end\nend, {wheel=true})',
    "editor.popup": 'local popup = editor.popup({anchor=button, placement="below_start", width=24}, function()\n    editor.create_text("Popup content")\nend)',
    "editor.close_popup": 'editor.close_popup(popup)',
    "editor.dialog": 'local dialog = editor.dialog({width=40}, function()\n    editor.create_text("Modal content")\nend, function() end)',
    "editor.close_dialog": 'editor.close_dialog(dialog)',
    "editor.window": 'local window, content = editor.window({title="Tools", width=48, padding=1}, function()\n    editor.create_text("Window content")\nend, function() end)',
    "editor.close_window": 'editor.close_window(window)',
    "editor.set_window_header": 'editor.set_window_header(window, header, true) -- header must belong to this window',
    "editor.message_box": 'editor.message_box({title="Notice", text="Hello",\n    buttons={{id="ok",text="OK"}}, cancel="ok"}, function(choice) end)',
    "editor.new_document": 'editor.new_document(view, function(status, error) end)',
    "editor.open_document": 'editor.open_document(view, function(status, error) end, "notes.txt")',
    "editor.save_document": 'editor.save_document(view, function(status, error) end)',
    "editor.save_document_as": 'editor.save_document_as(view, function(status, error) end)',
    "editor.close_document": 'editor.close_document(view, function(status, error) end)',
    "editor.tabs": 'local tabs = editor.tabs({region="center", height="fill"})',
    "editor.document_tabs": 'local documents = editor.document_tabs({parent=panel, line_numbers=true})',
    "DefaultPlugin.create_tab": 'local host = editor.plugins.require("default")\nlocal tab = host.create_tab({title="Tools"}, function() editor.create_text("Content") end)',
    "editor.on_document_state": 'editor.on_document_state(view, function(status)\n    -- Observe path, dirty flag, document ID, version, and outcome.\nend)',
    "editor.on_layout": 'editor.on_layout(owner, function(rect)\n    editor.set_text(label, tostring(rect.width) .. " cells")\nend)',
    "editor.text_width": 'local cells = editor.text_width("Hello")',
    "editor.text_height": 'local rows = editor.text_height("A wrapped label", 8)',
    "editor.plugin_list": 'local list = editor.plugin_list({parent=panel, width="fill", height="fill"})',
    "editor.plugin_settings": 'editor.plugin_settings({folder="my_plugin", name="My plugin"})',
    "editor.set_visible": 'editor.set_visible(panel, false)',
    "editor.remove": 'editor.remove(panel) -- direct UI removal, not a document close workflow',
    "editor.request_exit": 'editor.request_exit() -- asks about every unsaved ordinary document',
    "editor.input_box": 'editor.input_box({title="Name", text="Enter a name:", value="Reader"}, function(value)\n    if value then editor.set_text(label, value) end\nend)',
    "editor.document_request": 'editor.document_request(view, {action="inspect"}, function(status, error) end)',
    "editor.set_window_input": 'editor.set_window_input(window, input.root, function(key, text)\n    -- Low-level field input override; prefer text_input for ordinary forms.\nend)',
    "editor.set_z_index": 'editor.set_z_index(panel, 10)',
    "editor.set_text": 'editor.set_text(label, "Updated", false)',
    "editor.set_style": 'editor.set_style(label, {foreground={r=230,g=240,b=250}, bold=true})',
    "editor.set_layout": 'editor.set_layout(label, {width="fill", height=2})',
    "editor.after": 'editor.after(1000, function() editor.set_text(label, "One second later") end)',
    "editor.now_ms": 'local started = editor.now_ms()',
    "editor.open_file": 'local ok, error = pcall(editor.open_file, editor.app.resource_path("plugins/my_plugin/manual.pdf"))',
    "editor.register_command": 'editor.register_command("my_plugin.show", function() editor.set_text(label, "Command") end)',
    "editor.unregister_command": 'local removed = editor.unregister_command("my_plugin.show")',
    "editor.bind_key": 'local binding = editor.bind_key("Ctrl+Alt+K", "my_plugin.show", {context="global"})',
    "editor.unbind_key": 'local removed = editor.unbind_key(binding)',
    "editor.run_command": 'editor.run_command("my_plugin.show")',
    "Application.arguments": 'local arguments = editor.app.arguments()',
    "Application.files": 'local paths, errors = editor.app.files()',
    "Application.resource_path": 'local path = editor.app.resource_path("plugins/my_plugin/data.txt")',
}

METHOD_EXAMPLES = {
    "TextInput:get_value": 'local value = input:get_value()',
    "TextInput:set_value": 'input:set_value("New draft")',
    "TextInput:select_all": 'input:select_all()',
    "TextInput:commit": 'local accepted = input:commit()',
    "TextInput:cancel": 'input:cancel()',
    "Checkbox:checked": 'local enabled = checkbox:checked()',
    "Checkbox:set_checked": 'checkbox:set_checked(false)',
    "GeneratedEditor:set_text": 'output:set_text("Latest frame", function(applied, error) end)',
    "StatusItem:set_text": 'item:set_text("Ready")',
    "StatusItem:set_style": 'item:set_style({foreground={r=120,g=220,b=170}})',
    "StatusItem:remove": 'local removed = item:remove()',
    "StatusBar:add_text": 'local item = bar:add_text({text="Ready"})',
    "StatusBar:add_button": 'local item = bar:add_button({text="Run"}, function(item) item:set_text("Done") end)',
    "StatusBar:destroy": 'bar:destroy()',
    "Tabs:add": 'local tab = tabs:add({title="Tools"}, function(tab) editor.create_text("Content") end)',
    "Tabs:select": 'local selected = tabs:select(tab)',
    "Tabs:active": 'local tab = tabs:active()',
    "Tabs:items": 'local items = tabs:items()',
    "Tabs:set_title": 'tabs:set_title(tab, "Updated")',
    "Tabs:move": 'tabs:move(tab, 1)',
    "Tabs:close": 'tabs:close(tab) -- requests on_close when supplied',
    "Tabs:remove": 'tabs:remove(tab) -- immediate removal without on_close',
    "Tabs:next": 'tabs:next()',
    "Tabs:previous": 'tabs:previous()',
    "Tabs:destroy": 'tabs:destroy()',
    "HostedTab:is_open": 'if tab:is_open() then --[[ continue feature work ]] end',
    "HostedTab:set_title": 'tab:set_title("Updated")',
    "HostedTab:select": 'tab:select()',
    "HostedTab:close": 'tab:close()',
    "DocumentTabs.new": 'documents.new()',
    "DocumentTabs.open": 'documents.open("notes.txt")',
    "DocumentTabs.save": 'documents.save()',
    "DocumentTabs.save_as": 'documents.save_as()',
    "DocumentTabs.next": 'documents.next()',
    "DocumentTabs.previous": 'documents.previous()',
    "DocumentTabs.set_line_numbers": 'documents.set_line_numbers(true)',
}
EXAMPLES.update(METHOD_EXAMPLES)
EXAMPLES.update({
    "editor.create_text_input": 'local field = editor.create_text_input("Draft", {parent=panel}, function(key, text)\n    -- Implement key handling and call set_text_input to display the new draft.\nend)',
    "editor.set_text_input": 'editor.set_text_input(field, "Draft", 5, 5, false)',
    "DocumentTabs.create_tab": 'local tab = documents.create_tab({title="Tools"}, function() editor.create_text("Content") end)',
})


def functions(source):
    """Return signature/doc blocks, ignoring declarations of local type placeholders."""
    result, pending = [], []
    for line in source.splitlines():
        if line.startswith("---"):
            pending.append(line)
        elif match := re.fullmatch(r"function (.+) end", line):
            result.append((match[1], pending))
            pending = []
        else:
            pending = []
    return result


def anchor(name):
    return "api-" + re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")


def public_signature(signature):
    receiver = re.split(r"[.:]", signature, maxsplit=1)[0]
    return ALIASES.get(receiver, receiver) + signature[len(receiver):]


def render_reference(source):
    items = functions(source)
    names = {signature.split("(", 1)[0] for signature, _ in items}
    if names != EXAMPLES.keys():
        raise ValueError(f"Call examples out of sync: missing={names-EXAMPLES.keys()}, stale={EXAMPLES.keys()-names}")
    output = ["# Lua function reference", "", "[API index](README.md) · [Types/options](types.md) · [Manual](../README.md)", "",
              "Generated from the public API declarations and reviewed call examples. Do not edit this page by hand.", "",
              "Examples are call fragments, not complete entry scripts. `owner`, `label`, `view`, `panel`, and `button`",
              "are retained live node IDs; `state` is a current editor snapshot and `snapshot` a document read result.",
              "Objects such as `input`, `tabs`, `documents`, `bar`, `item`, `output`, and `tab` come from their documented",
              "constructors. `host` and `syntax` come from `editor.plugins.require` and require their providers.",
              "Never replace these variables with invented numeric IDs. See the walkthroughs for complete lifecycles.", "", "## Functions", ""]
    for signature, _ in items:
        name = signature.split("(", 1)[0]
        output.append(f"- [{public_signature(signature)}](#{anchor(name)})")
    for signature, block in items:
        name = signature.split("(", 1)[0]
        output += ["", f'<a id="{anchor(name)}"></a>', "", f"## `{public_signature(signature)}`", ""]
        description = [line[4:] for line in block if line.startswith("--- ")]
        output += description + ([""] if description else [])
        parameters = [line[len("---@param "):] for line in block if line.startswith("---@param ")]
        returns = [line[len("---@return "):] for line in block if line.startswith("---@return ")]
        for label, values in [("Parameters", parameters), ("Returns", returns)]:
            if values:
                output += [f"**{label}**", ""] + [f"- `{value}`" for value in values] + [""]
        output += ["**Call example**", "", "```lua", EXAMPLES[name], "```"]
    return "\n".join(output) + "\n"


def render_types(source):
    output = ["# Lua types and options", "", "[API index](README.md) · [Functions](reference.md)", "",
              "Generated from the public contracts. `?` means optional; `|` denotes alternatives. An inherited",
              "type also accepts fields of its base type. Omitted values follow the notes/defaults below.", ""]
    lines = source.splitlines()
    for index, line in enumerate(lines):
        if line.startswith("---@alias "):
            output += ["```lua", line, "```", ""]
        if not line.startswith("---@class "):
            continue
        name = line[len("---@class "):]
        output += [f"## `{name}`", ""]
        fields = []
        for following in lines[index + 1:]:
            if following.startswith("---@field "):
                fields.append(following[len("---@field "):])
            elif following.startswith("--- "):
                continue
            else:
                break
        output += ([f"- `{field}`" for field in fields] if fields else
                   ["API object; see its methods in the [function reference](reference.md)."])
        output += [""]
    return "\n".join(output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Fail instead of updating stale pages")
    args = parser.parse_args()
    source = (ROOT / "lua_api/editor.lua").read_text(encoding="utf-8-sig")
    outputs = {"reference.md": render_reference(source), "types.md": render_types(source)}
    for filename, content in outputs.items():
        path = ROOT / "docs/plugins/api" / filename
        if args.check:
            if not path.exists() or path.read_text(encoding="utf-8") != content:
                raise SystemExit(f"Regenerate {path.relative_to(ROOT)}")
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8")
    print(f"Plugin reference: {len(functions(source))} functions, all with call examples")


if __name__ == "__main__":
    main()
