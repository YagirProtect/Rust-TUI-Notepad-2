use super::c_document::Document;
use std::ops::Range;

fn equal(left: char, right: char, match_case: bool) -> bool {
    if match_case {
        left == right
    } else {
        left.to_lowercase().eq(right.to_lowercase())
    }
}

impl Document {
    /// Find nonoverlapping literal matches using Unicode character offsets.
    /// Scan stored lines without copying the entire document into one buffer.
    #[must_use]
    pub fn find_matches(&self, query: &str, match_case: bool) -> Vec<Range<usize>> {
        let pattern: Vec<_> = query.chars().collect();
        if pattern.is_empty() {
            return Vec::new();
        }
        let mut prefix = vec![0; pattern.len()];
        // The matched prefix length allows a mismatch to resume the search
        // without rereading earlier document characters (the KMP algorithm).
        for index in 1..pattern.len() {
            let mut matched = prefix[index - 1];
            while matched > 0 && !equal(pattern[index], pattern[matched], match_case) {
                matched = prefix[matched - 1];
            }
            if equal(pattern[index], pattern[matched], match_case) {
                matched += 1;
            }
            prefix[index] = matched;
        }
        let lines = self.text();
        let chars = lines.iter().enumerate().flat_map(|(index, line)| {
            line.chars()
                .chain((index + 1 < lines.len()).then_some('\n'))
        });
        let mut result = Vec::new();
        let mut matched = 0;
        for (position, character) in chars.enumerate() {
            while matched > 0 && !equal(character, pattern[matched], match_case) {
                matched = prefix[matched - 1];
            }
            if equal(character, pattern[matched], match_case) {
                matched += 1;
            }
            if matched == pattern.len() {
                result.push(position + 1 - matched..position + 1);
                matched = 0;
            }
        }
        result
    }
}
