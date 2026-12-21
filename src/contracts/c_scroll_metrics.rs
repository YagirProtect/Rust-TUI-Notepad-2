#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ScrollMetrics {
    pub content_length: usize,
    pub viewport_length: usize,
    pub offset: usize,
}

impl ScrollMetrics {
    #[must_use]
    pub fn new(content_length: usize, viewport_length: usize, offset: usize) -> Self {
        Self {
            content_length,
            viewport_length,
            offset: offset.min(content_length.saturating_sub(viewport_length)),
        }
    }

    #[must_use]
    pub fn max_offset(self) -> usize {
        self.content_length.saturating_sub(self.viewport_length)
    }

    #[must_use]
    pub fn thumb(self, track: usize) -> (usize, usize) {
        if track == 0 || self.viewport_length == 0 {
            return (0, 0);
        }
        if self.max_offset() == 0 {
            return (0, track);
        }
        let length = ((self.viewport_length as u128 * track as u128) / self.content_length as u128)
            .max(1)
            .min(track as u128) as usize;
        let start = (self.offset.min(self.max_offset()) as u128 * (track - length) as u128
            / self.max_offset() as u128) as usize;
        (start, length)
    }
}
