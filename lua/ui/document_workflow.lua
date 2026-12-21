local editor = ...
local pending = {}
local exiting = false
local unsaved_messages = {
    close = "Save changes before closing this document?",
    open = "Save changes before opening another document?",
    new = "Save changes before creating a new document?",
}

local function document_operation(view, operation, completed, requested_path)
    if exiting or pending[view] then
        return
    end
    pending[view] = true
    local function finish(result, error)
        pending[view] = nil
        if completed then
            completed(result, error)
        end
    end
    local function fail(error)
        pending[view] = nil
        editor.message_box(
            { title = "Error", text = error, buttons = { { id = "cancel", text = "Close" } } },
            function() end
        )
        finish(nil, error)
    end
    editor.document_request(view, { action = "inspect" }, function(status, error)
        if error then
            fail(error)
            return
        end
        local function replace(save, path, open_path)
            editor.document_request(view, {
                action = operation,
                document_id = status.document_id,
                version = status.version,
                save = save,
                path = path,
                open_path = open_path or requested_path,
            }, function(result, error)
                if error then
                    fail(error)
                    return
                end
                if result.outcome == "needs_path" then
                    editor.input_box({
                        title = "Save document",
                        width = 64,
                        text = "Enter a path for the new file:",
                    }, function(path)
                        if path then
                            replace(true, path)
                        else
                            finish({ outcome = "cancelled" })
                        end
                    end)
                elseif result.outcome == "needs_open_path" then
                    editor.input_box({
                        title = "Open document",
                        width = 64,
                        text = "Enter a path to an existing file:",
                        confirm_text = "Open",
                    }, function(selected)
                        if selected then
                            replace(false, nil, selected)
                        else
                            finish({ outcome = "cancelled" })
                        end
                    end)
                else
                    finish(result)
                end
            end)
        end
        if operation == "save" or operation == "save_as" then
            replace(true)
            return
        end
        if not status.dirty then
            replace(false)
            return
        end
        editor.message_box({
            title = "Unsaved changes",
            width = 64,
            text = unsaved_messages[operation] or unsaved_messages.new,
            buttons = {
                { id = "save", text = "Save" },
                { id = "discard", text = "Don't Save" },
                { id = "cancel", text = "Cancel" },
            },
        }, function(action)
            if action == "discard" then
                replace(false)
            elseif action == "save" then
                replace(true)
            else
                finish({ outcome = "cancelled" })
            end
        end)
    end)
end

function editor.new_document(view, completed)
    document_operation(view, "new", completed)
end
function editor.open_document(view, completed, path)
    document_operation(view, "open", completed, path)
end
function editor.save_document(view, completed)
    document_operation(view, "save", completed)
end
function editor.save_document_as(view, completed)
    document_operation(view, "save_as", completed)
end
function editor.close_document(view, completed)
    document_operation(view, "close", completed)
end

function editor.request_exit()
    if exiting or next(pending) then
        return
    end
    exiting = true
    local function fail(error)
        exiting = false
        editor.message_box(
            { title = "Error", text = error, buttons = { { id = "cancel", text = "Close" } } },
            function() end
        )
    end
    editor.document_request(0, { action = "inspect_exit" }, function(snapshot, error)
        if error then
            fail(error)
            return
        end
        local documents = snapshot.documents
        local function next_document(index)
            local doc = documents[index]
            if not doc then
                editor.document_request(
                    0,
                    { action = "exit", documents = documents },
                    function(_, error)
                        exiting = false
                        if error then
                            fail(error)
                        end
                    end
                )
                return
            end
            if not doc.dirty then
                next_document(index + 1)
                return
            end
            local function save(path)
                editor.document_request(0, {
                    action = "save_for_exit",
                    document_id = doc.document_id,
                    version = doc.version,
                    path = path,
                }, function(result, error)
                    if error then
                        fail(error)
                        return
                    end
                    if result.outcome == "needs_path" then
                        editor.input_box({
                            title = "Save document",
                            width = 64,
                            text = "Enter a path for the new file:",
                        }, function(path)
                            if path then
                                save(path)
                            else
                                exiting = false
                            end
                        end)
                    elseif result.outcome == "cancelled" then
                        exiting = false
                    else
                        next_document(index + 1)
                    end
                end)
            end
            local name = doc.path or ("Untitled (" .. doc.document_id .. ")")
            editor.message_box({
                title = "Unsaved changes",
                width = 64,
                text = "Save changes to " .. name .. " before exiting?",
                buttons = {
                    { id = "save", text = "Save" },
                    { id = "discard", text = "Don't Save" },
                    { id = "cancel", text = "Cancel" },
                },
            }, function(action)
                if action == "save" then
                    save()
                elseif action == "discard" then
                    next_document(index + 1)
                else
                    exiting = false
                end
            end)
        end
        next_document(1)
    end)
end
