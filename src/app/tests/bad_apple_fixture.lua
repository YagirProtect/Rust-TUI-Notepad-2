playback_ms = 0
video_closed = false
video_reads = 0
media_launches = 0
editor.now_ms = function()
    return playback_ms
end
editor.open_file = function()
    media_launches = media_launches + 1
    error("ASCII playback must not launch an external application")
end
io.open = function(path, mode)
    assert(path == editor.app.resource_path("plugins/bad_apple/frames.txt") and mode == "rb")
    if missing_frames then
        return nil
    end
    local frame = 1
    return {
        seek = function(self, mode, offset)
            if mode == "end" then
                return invalid_frames and 123 or frame_count * 3492
            end
            assert(not video_closed and offset % 3492 == 0)
            frame = offset // 3492 + 1
            return offset
        end,
        read = function(self, bytes)
            assert(not video_closed and bytes == 3492 and media_launches == 0)
            video_reads = video_reads + 1
            if fail_read then
                error("read failed")
            end
            return string.rep(string.rep(string.char(65 + frame - 1), 96) .. "\n", 36)
        end,
        close = function(self)
            assert(not video_closed, "File must be closed exactly once")
            video_closed = true
        end,
    }
end
