use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Debug)]
pub(crate) struct Word {
    pub text: String,
    pub focus: Range<usize>,
    pub letters: usize,
}

impl Word {
    pub fn new(text: &str) -> Self {
        let graphemes: Vec<_> = text.grapheme_indices(true).collect();
        let letters: Vec<_> = graphemes
            .iter()
            .filter(|(_, grapheme)| grapheme.chars().any(char::is_alphabetic))
            .collect();
        let target = match letters.len() {
            0..=3 => 0,
            4..=5 => 1,
            6..=9 => 2,
            10..=12 => 3,
            n => (usize::BITS - (n - 1).leading_zeros()) as usize,
        };
        let &(start, grapheme) = letters
            .get(target)
            .copied()
            .or_else(|| graphemes.first())
            .unwrap_or(&(0, ""));
        Self {
            text: text.into(),
            focus: start..start + grapheme.len(),
            letters: letters.len(),
        }
    }

    pub fn parts(&self) -> (&str, &str, &str) {
        (
            &self.text[..self.focus.start],
            &self.text[self.focus.clone()],
            &self.text[self.focus.end..],
        )
    }
}

pub(crate) fn tokenize(text: &str) -> Vec<Word> {
    text.split_whitespace().map(Word::new).collect()
}
