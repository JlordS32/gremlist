use std::ops::Range;

use serde::{Deserialize, Serialize};

pub const BOLD: u8 = 1;
pub const ITALIC: u8 = 2;
pub const UNDER: u8 = 4;
pub const STRIKE: u8 = 8;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Marks(Vec<(usize, u8)>);

impl Marks {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn gather(letters: &[u8]) -> Self {
        if letters.iter().all(|style| *style == 0) {
            return Self::default();
        }
        Self(
            letters
                .chunk_by(|a, b| a == b)
                .map(|run| (run.len(), run[0]))
                .collect(),
        )
    }

    fn spread(&self, len: usize) -> Vec<u8> {
        let mut letters: Vec<u8> = self
            .0
            .iter()
            .flat_map(|(count, style)| std::iter::repeat_n(*style, (*count).min(len)))
            .take(len)
            .collect();
        letters.resize(len, 0);
        letters
    }

    pub fn runs(&self, text: &str) -> Vec<(Range<usize>, u8)> {
        let mut at = 0;
        let mut out: Vec<(Range<usize>, u8)> = Vec::new();
        for (letter, style) in text.chars().zip(self.spread(text.chars().count())) {
            let end = at + letter.len_utf8();
            match out.last_mut() {
                Some((range, last)) if *last == style => range.end = end,
                _ => out.push((at..end, style)),
            }
            at = end;
        }
        out
    }

    pub fn cut(&self, range: Range<usize>) -> Self {
        Self::gather(&self.spread(range.end)[range])
    }

    pub fn join(&self, len: usize, other: &Self) -> Self {
        let mut letters = self.spread(len + 1);
        letters.extend(
            other
                .0
                .iter()
                .flat_map(|(count, style)| std::iter::repeat_n(*style, (*count).min(100_000))),
        );
        Self::gather(&letters)
    }

    pub fn at_cursor(&self, spot: usize) -> u8 {
        spot.checked_sub(1).map_or(0, |i| self.spread(spot)[i])
    }

    pub fn shared(&self, range: Range<usize>) -> u8 {
        self.spread(range.end)[range]
            .iter()
            .fold(u8::MAX, |all, style| all & style)
    }

    pub fn toggle(&self, len: usize, range: Range<usize>, style: u8) -> Self {
        let mut letters = self.spread(len);
        let everywhere = self.shared(range.clone()) & style != 0;
        for letter in &mut letters[range] {
            *letter = if everywhere {
                *letter & !style
            } else {
                *letter | style
            };
        }
        Self::gather(&letters)
    }

    pub fn after_edit(&self, old: &str, new: &str, cursor: Option<usize>, pen: Option<u8>) -> Self {
        let old: Vec<char> = old.chars().collect();
        let new: Vec<char> = new.chars().collect();
        let short = old.len().min(new.len());
        let after = new.len() - cursor.unwrap_or(new.len()).min(new.len());
        let limit = if cursor.is_some() { after } else { short };
        let tail = old
            .iter()
            .rev()
            .zip(new.iter().rev())
            .take(limit.min(short))
            .take_while(|(a, b)| a == b)
            .count();
        let head = old
            .iter()
            .zip(&new)
            .take(short - tail)
            .take_while(|(a, b)| a == b)
            .count();
        let was = self.spread(old.len());
        let replaced = head < old.len() - tail;
        let style = pen.unwrap_or_else(|| match head {
            _ if replaced => was[head],
            0 => 0,
            _ => was[head - 1],
        });
        let mut letters = was[..head].to_vec();
        letters.resize(new.len() - tail, style);
        letters.extend(&was[old.len() - tail..]);
        Self::gather(&letters)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bold(len: usize, range: Range<usize>) -> Marks {
        Marks::default().toggle(len, range, BOLD)
    }

    #[test]
    fn toggling_twice_leaves_nothing_behind() {
        let marks = bold(5, 1..3);
        assert_eq!(marks.runs("hello"), [(0..1, 0), (1..3, BOLD), (3..5, 0)]);
        assert!(marks.toggle(5, 1..3, BOLD).is_empty());
    }

    #[test]
    fn a_half_bold_selection_becomes_all_bold() {
        assert_eq!(bold(4, 0..2).toggle(4, 0..4, BOLD), bold(4, 0..4));
    }

    #[test]
    fn typing_inside_bold_stays_bold_and_after_plain_stays_plain() {
        let marks = bold(5, 0..2);
        assert_eq!(
            marks.after_edit("ab cd", "abb cd", Some(3), None),
            bold(6, 0..3)
        );
        assert_eq!(
            marks.after_edit("ab cd", "ab cdd", Some(6), None),
            bold(6, 0..2)
        );
    }

    #[test]
    fn the_cursor_settles_which_repeated_letter_was_typed() {
        let marks = bold(2, 1..2);
        assert_eq!(
            marks.after_edit("aa", "aaa", Some(1), None).runs("aaa"),
            [(0..2, 0), (2..3, BOLD)]
        );
        assert_eq!(
            marks.after_edit("aa", "aaa", Some(3), None).runs("aaa"),
            [(0..1, 0), (1..3, BOLD)]
        );
    }

    #[test]
    fn a_chosen_style_applies_to_what_is_typed_next() {
        let marks = Marks::default().after_edit("ab", "abc", Some(3), Some(ITALIC | UNDER));
        assert_eq!(marks.runs("abc"), [(0..2, 0), (2..3, ITALIC | UNDER)]);
    }

    #[test]
    fn deleting_and_replacing_keep_the_rest() {
        let marks = bold(6, 3..6);
        assert_eq!(
            marks.after_edit("abcdef", "adef", Some(1), None),
            bold(4, 1..4)
        );
        assert_eq!(
            marks.after_edit("abcdef", "abcx", Some(4), None),
            bold(4, 3..4)
        );
        assert!(marks.after_edit("abcdef", "", Some(0), None).is_empty());
    }

    #[test]
    fn letters_of_any_width_and_short_or_long_runs_are_safe() {
        assert_eq!(
            bold(3, 1..2).runs("né🎉"),
            [(0..1, 0), (1..3, BOLD), (3..7, 0)]
        );
        let odd: Marks = serde_json::from_str("[[9999999999999,1]]").unwrap();
        assert_eq!(odd.runs("ab"), [(0..2, BOLD)]);
        assert!(bold(6, 4..6).runs("").is_empty());
    }
}
