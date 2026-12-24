//! Technical terms inside sentences, with their explanations.

use crate::Texts;

const TERMS: &[&str] = &[
    "term-lossy",
    "term-upsampling",
    "term-traces",
    "term-alignment",
    "term-cutoff",
    "term-khz",
    "term-checksum",
    "term-bits",
    "term-master",
    "term-dynamics",
    "term-dr",
    "term-lufs",
    "term-lra",
    "term-dbtp",
    "term-mono",
    "term-dsd",
];

/// A stretch of a sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece<'a> {
    pub text: &'a str,
    /// What it means, if it is a technical term.
    pub help: Option<String>,
}

impl Texts {
    /// Splits a sentence around its technical terms, each explained once.
    pub fn terms<'a>(&self, sentence: &'a str) -> Vec<Piece<'a>> {
        let mut found: Vec<(usize, usize, &str)> = Vec::new();
        for term in TERMS {
            let words = self.get(term, &[]);
            let first = words.split('|').filter_map(|w| find(sentence, w)).min();
            found.extend(first.map(|(start, end)| (start, end, *term)));
        }
        found.sort_unstable();
        let mut pieces = Vec::new();
        let mut at = 0;
        let mut push = |from: usize, to: usize, help| {
            if let Some(text) = sentence.get(from..to).filter(|text| !text.is_empty()) {
                pieces.push(Piece { text, help });
            }
        };
        for (start, end, term) in found {
            // Two terms can share words.
            if start >= at {
                push(at, start, None);
                push(start, end, Some(self.get(&format!("{term}-help"), &[])));
                at = end;
            }
        }
        push(at, sentence.len(), None);
        pieces
    }
}

/// The first place where `words` are whole words.
fn find(sentence: &str, words: &str) -> Option<(usize, usize)> {
    sentence.match_indices(words).find_map(|(start, _)| {
        let end = start + words.len();
        let letter = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        let before = sentence.get(..start)?.chars().next_back();
        let after = sentence.get(end..)?.chars().next();
        (!letter(before) && !letter(after)).then_some((start, end))
    })
}
