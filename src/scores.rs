//! The high score table and scores.txt.
//!
//! File format: one entry per line, "INITIALS SCORE LEVEL", e.g. "ABC 12400 7".

use std::path::Path;

pub const MAX_ENTRIES: usize = 10;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HighScore {
    pub initials: String,
    pub score: u32,
    pub level: u32,
}

impl HighScore {
    pub fn to_line(&self) -> String {
        format!("{} {} {}", self.initials, self.score, self.level)
    }
}

fn parse_line(line: &str) -> Option<HighScore> {
    let mut parts = line.split_whitespace();
    let initials = parts.next()?;
    let score = parts.next()?.parse().ok()?;
    let level = parts.next()?.parse().ok()?;
    if parts.next().is_some()
        || initials.len() != 3
        || !initials.chars().all(|c| c.is_ascii_uppercase())
    {
        return None;
    }
    Some(HighScore {
        initials: initials.to_string(),
        score,
        level,
    })
}

/// Parses the file contents: bad lines are skipped, entries are sorted
/// (highest first, file order kept for ties) and only the top 10 kept.
pub fn parse(text: &str) -> Vec<HighScore> {
    let mut list: Vec<HighScore> = text.lines().filter_map(parse_line).collect();
    list.sort_by_key(|e| std::cmp::Reverse(e.score));
    list.truncate(MAX_ENTRIES);
    list
}

pub fn format(list: &[HighScore]) -> String {
    list.iter().map(|e| e.to_line() + "\n").collect()
}

/// Where a score would go: below any existing equal scores.
fn position(list: &[HighScore], score: u32) -> usize {
    list.iter().take_while(|e| e.score >= score).count()
}

pub fn qualifies(list: &[HighScore], score: u32) -> bool {
    position(list, score) < MAX_ENTRIES
}

/// Inserts an entry, returning its index if it made the top 10.
pub fn insert(list: &mut Vec<HighScore>, entry: HighScore) -> Option<usize> {
    let index = position(list, entry.score);
    if index >= MAX_ENTRIES {
        return None;
    }
    list.insert(index, entry);
    list.truncate(MAX_ENTRIES);
    Some(index)
}

/// A missing or unreadable file gives an empty list.
pub fn load(path: &Path) -> Vec<HighScore> {
    std::fs::read_to_string(path)
        .map(|text| parse(&text))
        .unwrap_or_default()
}

pub fn save(path: &Path, list: &[HighScore]) -> std::io::Result<()> {
    std::fs::write(path, format(list))
}
