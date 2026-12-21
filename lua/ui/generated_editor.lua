local editor = ...

function editor.create_generated_editor(options)
    local settings = {}
    for key, value in pairs(options or {}) do
        settings[key] = value
    end
    settings.generated = true
    local view = editor.create_editor(settings)
    local document_id
    return {
        view = view,
        set_text = function(self, text, completed)
            editor.set_generated_text(view, text, document_id, function(status, error)
                if status then
                    document_id = status.document_id
                end
                if completed then
                    completed(status ~= nil, error)
                end
            end)
        end,
    }
end
