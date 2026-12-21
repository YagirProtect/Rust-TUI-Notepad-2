-- Frames: https://github.com/trung-kieen/bad-apple-ascii
-- Resolve resources from the application root, independently of the launch directory.
local default = editor.plugins.require("default")
local fps, width, height = 30, 96, 36
local bytes_per_frame = (width + 1) * height
local frame_path = editor.app.resource_path("plugins/bad_apple/frames.txt")
local video = io.open(frame_path, "rb")

if not video then
    default.create_tab({ title = "Bad Apple" }, function()
        editor.create_text("Bad Apple: frames not found.")
        editor.create_text(
            "Run: powershell -File plugins/bad_apple/download_frames.ps1",
            { wrap = true, height = "auto" }
        )
    end)
    return
end

local size = assert(video:seek("end"))
if size == 0 or size % bytes_per_frame ~= 0 then
    video:close()
    error("Bad Apple: invalid frame format in " .. frame_path)
end

local stopped = false
local function stop()
    if stopped then
        return
    end
    stopped = true
    video:close()
end
local screen, status
local tab = default.create_tab({ title = "Bad Apple", on_close = stop }, function()
    status = editor.create_text("Bad Apple — 96x36, 30 FPS")
    screen = editor.create_generated_editor({
        width = "fill",
        height = "fill",
        line_numbers = false,
        style = {
            foreground = { r = 235, g = 235, b = 235 },
            background = { r = 15, g = 17, b = 22 },
        },
    })
end)

--[[ Optional integration example, intentionally disabled:
-- Open a user-supplied companion file through the OS-associated application.
-- This starts an external application; it does not play media inside this editor.
local companion = editor.app.resource_path("plugins/bad_apple/companion.mp4")
local opened, launch_error = pcall(editor.open_file, companion)
if not opened then
    editor.set_text(status, "Companion file could not be opened: " .. tostring(launch_error))
end
]]

local frame_count = size // bytes_per_frame
local started_at = editor.now_ms()
local last_frame = 0
local play
play = function()
    if stopped or not tab:is_open() then
        stop()
        return
    end
    local elapsed = editor.now_ms() - started_at
    local frame = math.floor(elapsed * fps / 1000) + 1
    if frame > frame_count then
        stop()
        editor.set_text(status, "Bad Apple — playback finished")
        tab:set_title("Bad Apple — finished")
        return
    end
    local function schedule()
        if stopped then
            return
        end
        local next_frame_at = math.ceil(frame * 1000 / fps)
        editor.after(math.max(1, next_frame_at - (editor.now_ms() - started_at)), play)
    end
    if frame == last_frame then
        schedule()
        return
    end
    local ok, text = pcall(function()
        assert(video:seek("set", (frame - 1) * bytes_per_frame))
        return assert(video:read(bytes_per_frame), "Bad Apple: could not read a frame")
    end)
    if not ok then
        stop()
        editor.set_text(status, tostring(text))
        return
    end
    last_frame = frame
    -- Wait for application completion: at most one frame request is pending.
    -- Only remove the final LF; spaces are part of the image.
    screen:set_text(text:sub(1, -2), function(applied)
        if not applied then
            stop()
            return
        end
        schedule()
    end)
end
play()
