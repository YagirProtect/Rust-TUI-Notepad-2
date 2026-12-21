local failures = {}

function failures.runtime()
    error("Error Demo: intentional runtime failure")
end

function failures.syntax()
    -- This generated chunk is intentionally invalid; its name appears in the diagnostic.
    local source = "local answer =\nreturn answer"
    local _, syntax_error = load(source, "error_demo/generated_syntax")
    error(syntax_error, 0)
end

function failures.limit()
    -- The host's Lua execution budget must interrupt this loop.
    while true do
    end
end

function failures.startup()
    error("Error Demo: intentional startup failure. Turn off fail_on_startup in plugin Settings.")
end

return failures
