local create_preferences = require("syntax_delimiters.preferences")
local create_settings = require("syntax_delimiters.settings")
local matcher = require("syntax_delimiters.matcher")
local languages = require("syntax.languages")
local highlighter = require("syntax.highlighter")
local syntax_palette = require("syntax.palette")

return function(editor, host)
    local folder = "syntax_delimiters"
    local documents, stopped, scheduled = {}, false, false
    local colors, last_setting, palette_error, button
    local preferences = create_preferences(editor, folder)
    local process, schedule
    local syntax

    local function syntax_api()
        if not syntax then
            local ok, api = pcall(editor.plugins.require, "syntax")
            if ok then
                syntax = api
            end
        end
        return syntax
    end
    local function language_for(document)
        local api = syntax_api()
        local id = api and api.get_language(document.info.document_id)
        return languages[id] or languages.detect(document.info.path)
    end
    local function refresh_palette()
        local setting = preferences.read()
        if setting.value == last_setting then
            return
        end
        colors, palette_error = setting.colors, setting.error
        last_setting = setting.value
        button:set_text(palette_error and "{!}" or "{}")
        button:set_style({
            foreground = palette_error and { r = 255, g = 130, b = 130 } or colors[1],
        })
        for _, document in pairs(documents) do
            document.dirty = true
        end
    end
    local function apply(document, language)
        if document.tokens_language ~= language.id then
            document.tokens =
                highlighter.highlight(document.snapshot.text, language, syntax_palette)
            document.tokens_language = language.id
        end
        local spans = matcher.highlight(document.snapshot.text, colors, document.tokens)
        editor.set_text_decorations(
            button.root,
            document.info.document_id,
            document.snapshot.version,
            spans
        )
        document.applied_language, document.dirty = language.id, false
    end
    process = function(document)
        if document.pending then
            return
        end
        local id, version = document.info.document_id, document.info.version
        local language = language_for(document)
        -- The syntax plugin has already analyzed the document; reuse its immutable snapshot.
        local api = syntax_api()
        local analysis = api and api.get_analysis and api.get_analysis(id)
        if analysis and analysis.version == version and analysis.language == language.id then
            document.snapshot, document.tokens = analysis, analysis.spans
            document.tokens_language = language.id
        end
        if document.snapshot and document.snapshot.version == version then
            apply(document, language)
            return
        end
        document.pending, document.dirty = true, false
        editor.documents.read(button.root, id, function(snapshot)
            document.pending = false
            if stopped or documents[id] ~= document or not snapshot then
                return
            end
            if snapshot.version == document.info.version then
                document.snapshot = snapshot
                document.tokens_language = nil
            end
            document.dirty = true
            schedule()
        end)
    end
    schedule = function()
        if scheduled or stopped then
            return
        end
        scheduled = true
        editor.after(0, function()
            scheduled = false
            if stopped then
                return
            end
            for _, document in pairs(documents) do
                if document.dirty then
                    process(document)
                end
            end
        end)
    end
    local function refresh()
        if stopped then
            return
        end
        refresh_palette()
        for _, document in pairs(documents) do
            if language_for(document).id ~= document.applied_language then
                document.dirty = true
            end
        end
        schedule()
    end
    local function open_settings()
        editor.plugin_settings({ folder = folder, name = "Syntax Delimiters" })
    end
    local settings = create_settings(editor, preferences, refresh)
    editor.plugins.register_settings(folder, settings.open)
    button = host.status_bar:add_button({ text = "{}" }, function()
        if not palette_error then
            open_settings()
            return
        end
        editor.message_box({
            title = "Delimiter palette",
            text = palette_error .. "\nUsing the default palette.",
            buttons = { { id = "settings", text = "Settings" }, { id = "cancel", text = "Cancel" } },
            cancel = "cancel",
        }, function(choice)
            if choice == "settings" then
                open_settings()
            end
        end)
    end)
    refresh_palette()
    editor.documents.watch(button.root, function(event)
        local id = event.document_id
        if event.kind == "closed" then
            documents[id] = nil
        elseif not event.read_only then
            local document = documents[id] or {}
            documents[id] = document
            document.info, document.dirty = event, true
            schedule()
        end
    end)
    local function poll()
        if stopped then
            return
        end
        refresh()
        editor.after(200, poll)
    end
    editor.after(200, poll)

    return {
        refresh = refresh,
        destroy = function()
            if stopped then
                return
            end
            stopped = true
            editor.plugins.register_settings(folder, nil)
            settings.destroy()
            documents = {}
            editor.documents.watch(button.root, nil)
            button:remove()
        end,
    }
end
