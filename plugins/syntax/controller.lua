local languages = require("syntax.languages")
local highlighter = require("syntax.highlighter")
local palette = require("syntax.palette")
local editing = require("syntax.editing")

return function(editor, host)
    local documents, active = {}, nil
    local button, set_language
    local function caption()
        local document = documents[active]
        button:set_text(document and document.language.name or "Plain Text")
    end

    local function request(document)
        if document.language.id == "text" then
            if document.decorated then
                editor.set_text_decorations(
                    button.root,
                    document.info.document_id,
                    document.info.version,
                    {}
                )
                document.decorated = false
                document.applied_language = nil
                document.spans = nil
                document.source = nil
            end
            return
        end
        if
            document.pending
            or document.applied_version == document.info.version
                and document.applied_language == document.language.id
        then
            return
        end
        document.pending = true
        local language = document.language
        local id = document.info.document_id
        editor.documents.read(button.root, id, function(snapshot)
            document.pending = false
            if documents[id] ~= document or not snapshot then
                return
            end
            if document.language ~= language or snapshot.version ~= document.info.version then
                request(document)
                return
            end
            local spans = highlighter.highlight(snapshot.text, language, palette)
            editor.set_text_decorations(button.root, id, snapshot.version, spans)
            document.applied_version, document.applied_language = snapshot.version, language.id
            document.spans = spans
            document.source = snapshot.text
            document.decorated = true
        end)
    end

    set_language = function(id, mode)
        local document = assert(documents[id], "Document is closed or has not been announced yet")
        assert(
            type(mode) == "string" and (mode == "auto" or type(languages[mode]) == "table"),
            "Unknown language: " .. tostring(mode)
        )
        document.manual = mode ~= "auto" and mode or nil
        document.language = document.manual and languages[document.manual]
            or languages.detect(document.info.path)
        request(document)
        caption()
    end

    button = host.status_bar:add_button({ text = "Plain Text" }, function()
        local id = active
        local document = documents[id]
        if not document then
            return
        end
        editor.popup({
            anchor = button.root,
            placement = "above_start",
            width = 28,
            height = "auto",
            style = {
                foreground = { r = 220, g = 229, b = 242 },
                background = {
                    r = 40,
                    g = 49,
                    b = 65,
                },
            },
        }, function(popup)
            local function item(title, mode, selected)
                local control = editor.create_button({
                    height = 1,
                    style = selected and { background = { r = 55, g = 79, b = 108 } } or nil,
                }, function()
                    editor.close_popup(popup)
                    if documents[id] then
                        set_language(id, mode)
                    end
                end)
                editor.create_text("  " .. title, { parent = control })
            end
            item("Auto Detect", "auto", not document.manual)
            editor.create_text("", { height = 1 })
            for _, language in ipairs(languages) do
                item(
                    language.name
                        .. (language.extension and " (." .. language.extension .. ")" or ""),
                    language.id,
                    language == document.language
                )
            end
        end)
    end)

    editor.documents.watch(button.root, function(event)
        local id = event.document_id
        if event.kind == "closed" then
            documents[id] = nil
        else
            local document = documents[id] or {}
            documents[id] = document
            document.info = event
            document.language = document.manual and languages[document.manual]
                or languages.detect(event.path)
            request(document)
        end
        caption()
    end)
    editor.on_editor_state(button.root, function(state)
        active = state and state.document_id
        caption()
    end)
    editor.on_editor_input(button.root, function(input)
        local document = documents[input.document_id]
        if not document then
            return nil
        end
        local current = document.applied_version == input.version
            and document.applied_language == document.language.id
        return editing.handle(
            input,
            document.language,
            current and document.spans or nil,
            current and document.source or nil
        )
    end)

    return {
        -- The snapshot is read-only so other plugins can reuse the analysis.
        get_analysis = function(id)
            local document = documents[id]
            if
                document
                and document.applied_version == document.info.version
                and document.applied_language == document.language.id
            then
                return {
                    document_id = id,
                    version = document.applied_version,
                    language = document.language.id,
                    text = document.source,
                    spans = document.spans,
                }
            end
        end,
        set_language = set_language,
        get_language = function(id)
            local document = documents[id]
            if document then
                return document.language.id, document.manual ~= nil
            end
        end,
    }
end
