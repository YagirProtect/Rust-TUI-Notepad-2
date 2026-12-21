local host = editor.plugins.require("default")
local active, item
local function message(text)
    editor.message_box({
        title = "Document tools",
        text = text,
        buttons = { { id = "close", text = "Close" } },
        cancel = "close",
    }, function() end)
end
item = host.status_bar:add_button({ text = "TODO" }, function()
    local state = active
    if not state then
        return
    end
    editor.documents.find(item.root, state.document_id, "TODO", true, function(result, error)
        if not result then
            message(error or "Document closed")
            return
        end
        local match = result.matches[1]
        if not match then
            message("No TODO found")
            return
        end
        editor.set_selection({
            owner = item.root,
            view = state.view,
            document_id = result.document_id,
            version = result.version,
            anchor = match.start,
            head = match["end"],
        })
        editor.message_box({
            title = "Replace TODO?",
            text = "Replace all TODO occurrences with DONE?",
            buttons = {
                { id = "replace", text = "Replace All" },
                { id = "cancel", text = "Cancel" },
            },
            cancel = "cancel",
        }, function(choice)
            if choice ~= "replace" then
                return
            end
            editor.documents.replace({
                owner = item.root,
                view = state.view,
                document_id = result.document_id,
                version = result.version,
                query = "TODO",
                replacement = "DONE",
                match_case = true,
            }, function(replaced, failure)
                message(replaced and ("Replaced " .. replaced.count) or tostring(failure))
            end)
        end)
    end)
end)
editor.on_editor_state(item.root, function(state)
    active = state
end)
editor.documents.watch(item.root, function(event)
    if event.kind == "closed" then
        return
    end
    editor.documents.read(item.root, event.document_id, function(snapshot)
        if not snapshot then
            return
        end
        local spans = {}
        -- Decorations use scalar offsets; utf8.codes itself yields byte offsets.
        local position = 0
        for _, codepoint in utf8.codes(snapshot.text) do
            if codepoint == string.byte("#") then
                spans[#spans + 1] = {
                    start = position,
                    ["end"] = position + 1,
                    foreground = { r = 255, g = 180, b = 90 },
                }
            end
            position = position + 1
        end
        editor.set_text_decorations(item.root, snapshot.document_id, snapshot.version, spans)
    end)
end)
