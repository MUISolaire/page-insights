//! Page Insights core: the text analysis behind the Chrome extension.
//!
//! This crate is compiled to WebAssembly (`wasm32-unknown-unknown`) and loaded
//! by `extension/popup.js`. The popup copies the page's text into WebAssembly
//! memory, calls [`analyze_text`], and reads back a small JSON string.
//!
//! The pure-Rust part ([`analyze`]) has no WebAssembly specifics, so it can be
//! unit-tested natively with `cargo test`.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

/// Average adult silent reading speed for English non-fiction, words/minute.
const READING_WPM: f64 = 238.0;

/// How many keywords to return.
const TOP_N: usize = 10;

/// Common English words left out of the keyword list.
const STOP_WORDS: &[&str] = &[
    "about", "above", "after", "again", "against", "all", "also", "and", "any", "are",
    "aren't", "because", "been", "before", "being", "below", "between", "both", "but",
    "can", "can't", "cannot", "could", "couldn't", "did", "didn't", "does", "doesn't",
    "doing", "don't", "down", "during", "each", "even", "ever", "every", "few", "for",
    "from", "further", "get", "gets", "got", "had", "hadn't", "has", "hasn't", "have",
    "haven't", "having", "her", "here", "here's", "hers", "herself", "him", "himself",
    "his", "how", "how's", "i'd", "i'll", "i'm", "i've", "into", "isn't", "it's", "its",
    "itself", "just", "let's", "like", "made", "make", "many", "may", "more", "most",
    "much", "must", "mustn't", "myself", "new", "nor", "not", "now", "off", "once",
    "one", "only", "other", "ought", "our", "ours", "ourselves", "out", "over", "own",
    "same", "say", "said", "says", "see", "shan't", "she", "she'd", "she'll", "she's",
    "should", "shouldn't", "since", "some", "still", "such", "than", "that", "that's",
    "the", "their", "theirs", "them", "themselves", "then", "there", "there's", "these",
    "they", "they'd", "they'll", "they're", "they've", "this", "those", "through", "too",
    "two", "under", "until", "upon", "use", "used", "using", "very", "was", "wasn't",
    "way", "we'd", "we'll", "we're", "we've", "well", "were", "weren't", "what",
    "what's", "when", "when's", "where", "where's", "which", "while", "who", "who's",
    "whom", "why", "why's", "will", "with", "within", "without", "won't", "would",
    "wouldn't", "yet", "you", "you'd", "you'll", "you're", "you've", "your", "yours",
    "yourself", "yourselves",
];

/// Everything the popup shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Insights {
    pub words: usize,
    pub unique_words: usize,
    /// Characters, not counting spaces or line breaks.
    pub characters: usize,
    pub sentences: usize,
    pub syllables: usize,
    pub reading_minutes: f64,
    /// Flesch reading-ease score (higher = easier). Meaningful for English.
    pub flesch: f64,
    pub top_words: Vec<(String, usize)>,
}

impl Insights {
    /// A plain-words label for the Flesch score.
    pub fn readability_label(&self) -> &'static str {
        if self.words == 0 {
            return "No text";
        }
        match self.flesch {
            s if s >= 90.0 => "Very easy",
            s if s >= 80.0 => "Easy",
            s if s >= 70.0 => "Fairly easy",
            s if s >= 60.0 => "Plain English",
            s if s >= 50.0 => "Fairly difficult",
            s if s >= 30.0 => "Difficult",
            _ => "Very difficult",
        }
    }

    /// Serialise to the JSON object the popup reads.
    pub fn to_json(&self) -> String {
        let mut s = String::with_capacity(256 + self.top_words.len() * 32);
        let _ = write!(
            s,
            "{{\"words\":{},\"unique_words\":{},\"characters\":{},\"sentences\":{},\
             \"syllables\":{},\"reading_minutes\":{:.2},\"flesch\":{:.1},\"readability\":",
            self.words,
            self.unique_words,
            self.characters,
            self.sentences,
            self.syllables,
            self.reading_minutes,
            self.flesch,
        );
        push_json_string(&mut s, self.readability_label());
        s.push_str(",\"top_words\":[");
        for (i, (word, count)) in self.top_words.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str("{\"word\":");
            push_json_string(&mut s, word);
            let _ = write!(s, ",\"count\":{count}}}");
        }
        s.push_str("]}");
        s
    }
}

/// Analyse a block of text.
pub fn analyze(text: &str) -> Insights {
    let mut words = 0usize;
    let mut syllables = 0usize;
    let mut unique: HashSet<String> = HashSet::new();
    let mut counts: HashMap<String, usize> = HashMap::new();
    let stop: HashSet<&str> = STOP_WORDS.iter().copied().collect();

    for word in words_of(text) {
        words += 1;
        syllables += count_syllables(word);

        let lower = normalise(word);
        if !stop.contains(lower.as_str()) {
            // Count "extension's" as "extension".
            let key = lower.strip_suffix("'s").unwrap_or(&lower);
            if key.chars().count() >= 3
                && key.chars().any(char::is_alphabetic)
                && !stop.contains(key)
            {
                *counts.entry(key.to_string()).or_insert(0) += 1;
            }
        }
        unique.insert(lower);
    }

    let sentences = count_sentences(text);
    let flesch = if words == 0 {
        0.0
    } else {
        let words_per_sentence = words as f64 / sentences.max(1) as f64;
        let syllables_per_word = syllables as f64 / words as f64;
        206.835 - 1.015 * words_per_sentence - 84.6 * syllables_per_word
    };

    let mut top_words: Vec<(String, usize)> = counts.into_iter().collect();
    top_words.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    top_words.truncate(TOP_N);

    Insights {
        words,
        unique_words: unique.len(),
        characters: text.chars().filter(|c| !c.is_whitespace()).count(),
        sentences,
        syllables,
        reading_minutes: words as f64 / READING_WPM,
        flesch,
        top_words,
    }
}

// ---------------------------------------------------------------------------
// Text helpers
// ---------------------------------------------------------------------------

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '\'' || c == '\u{2019}' || c == '-'
}

fn is_word_edge(c: char) -> bool {
    c == '\'' || c == '\u{2019}' || c == '-'
}

/// Split text into words, keeping inner apostrophes and hyphens
/// ("don't", "well-known") but dropping stray punctuation.
fn words_of(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !is_word_char(c))
        .map(|w| w.trim_matches(is_word_edge))
        .filter(|w| w.chars().any(char::is_alphanumeric))
}

fn normalise(word: &str) -> String {
    word.to_lowercase().replace('\u{2019}', "'")
}

/// Sentences end at `!`, `?`, `…`, a line break, or a `.` followed by
/// whitespace (so "3.14" and "example.com" don't split). Segments with no
/// words in them are not counted.
fn count_sentences(text: &str) -> usize {
    let mut count = 0;
    let mut has_word = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let boundary = match c {
            '!' | '?' | '\n' | '\u{2026}' => true,
            '.' => chars.peek().is_none_or(|next| next.is_whitespace()),
            _ => false,
        };
        if boundary {
            if has_word {
                count += 1;
                has_word = false;
            }
        } else if c.is_alphanumeric() {
            has_word = true;
        }
    }
    if has_word {
        count += 1;
    }
    count
}

/// English syllable estimate: vowel groups, minus a silent final "e"
/// ("make" = 1) but not "-le" after a consonant ("table" = 2).
fn count_syllables(word: &str) -> usize {
    let letters: Vec<char> = word
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphabetic())
        .collect();
    if letters.is_empty() {
        return 1; // numbers and the like
    }
    let is_vowel = |c: char| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y');

    let mut count = 0;
    let mut prev_vowel = false;
    for &c in &letters {
        let v = is_vowel(c);
        if v && !prev_vowel {
            count += 1;
        }
        prev_vowel = v;
    }

    let n = letters.len();
    if n > 2 && count > 1 && letters[n - 1] == 'e' && !is_vowel(letters[n - 2]) {
        let consonant_le = letters[n - 2] == 'l' && !is_vowel(letters[n - 3]);
        if !consonant_le {
            count -= 1;
        }
    }
    count.max(1)
}

fn push_json_string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

// ---------------------------------------------------------------------------
// WebAssembly interface (called from extension/popup.js)
// ---------------------------------------------------------------------------

thread_local! {
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Reserve `len` bytes in WebAssembly memory for JavaScript to write into.
#[no_mangle]
pub extern "C" fn alloc_bytes(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// Free memory reserved with [`alloc_bytes`].
///
/// # Safety
/// `ptr` must come from `alloc_bytes(cap)` and not have been freed already.
#[no_mangle]
pub unsafe extern "C" fn free_bytes(ptr: *mut u8, cap: usize) {
    drop(Vec::from_raw_parts(ptr, 0, cap));
}

/// Analyse `len` bytes of UTF-8 text at `ptr`. Returns a pointer to the JSON
/// result; its length comes from [`result_len`]. The result stays valid until
/// the next call.
///
/// # Safety
/// `ptr..ptr + len` must be readable memory.
#[no_mangle]
pub unsafe extern "C" fn analyze_text(ptr: *const u8, len: usize) -> *const u8 {
    let bytes = if len == 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(ptr, len)
    };
    let text = String::from_utf8_lossy(bytes);
    let json = analyze(&text).to_json();
    OUTPUT.with(|out| {
        let mut out = out.borrow_mut();
        *out = json;
        out.as_ptr()
    })
}

/// Length in bytes of the JSON produced by the last [`analyze_text`] call.
#[no_mangle]
pub extern "C" fn result_len() -> usize {
    OUTPUT.with(|out| out.borrow().len())
}

// ---------------------------------------------------------------------------
// Tests: `cargo test`
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_with_apostrophes_and_hyphens() {
        let r = analyze("Don't panic -- it's a well-known fact.");
        assert_eq!(r.words, 6); // don't, panic, it's, a, well-known, fact
    }

    #[test]
    fn sentences_ignore_decimals_and_domains() {
        assert_eq!(count_sentences("Pi is 3.14 roughly. Visit example.com today! Ok?"), 3);
        assert_eq!(count_sentences("Heading\nBody text here."), 2);
        assert_eq!(count_sentences("...!!!"), 0);
        assert_eq!(count_sentences("no terminator"), 1);
    }

    #[test]
    fn syllables_estimate() {
        for (word, expected) in [
            ("make", 1),
            ("the", 1),
            ("table", 2),
            ("people", 2),
            ("reading", 2),
            ("beautiful", 3),
            ("scale", 1),
            ("yes", 1),
            ("2026", 1),
        ] {
            assert_eq!(count_syllables(word), expected, "{word}");
        }
    }

    #[test]
    fn top_words_skip_stop_words_and_rank_by_count() {
        let r = analyze("Rust rust RUST wasm wasm chrome. The the the and and.");
        assert_eq!(
            r.top_words,
            vec![
                ("rust".to_string(), 3),
                ("wasm".to_string(), 2),
                ("chrome".to_string(), 1),
            ]
        );
        assert_eq!(r.unique_words, 5); // rust, wasm, chrome, the, and
    }

    #[test]
    fn possessives_merge_into_keyword() {
        let r = analyze("The extension's popup. The extension\u{2019}s icon. One extension. It's here.");
        assert_eq!(r.top_words[0], ("extension".to_string(), 3));
        assert!(r.top_words.iter().all(|(w, _)| w != "it"));
    }

    #[test]
    fn empty_text() {
        let r = analyze("   \n\t ");
        assert_eq!(r.words, 0);
        assert_eq!(r.sentences, 0);
        assert_eq!(r.flesch, 0.0);
        assert_eq!(r.readability_label(), "No text");
    }

    #[test]
    fn simple_text_reads_as_easy() {
        let r = analyze("The cat sat on the mat. The dog ran to the park. We had fun.");
        assert!(r.flesch > 90.0, "flesch = {}", r.flesch);
        assert_eq!(r.readability_label(), "Very easy");
    }

    #[test]
    fn json_escapes_special_characters() {
        let mut s = String::new();
        push_json_string(&mut s, "a\"b\\c\nd\u{1}");
        assert_eq!(s, r#""a\"b\\c\nd\u0001""#);
    }

    #[test]
    fn wasm_interface_round_trip() {
        let text = "Hello world. Hello Rust!";
        let bytes = text.as_bytes();
        unsafe {
            let ptr = alloc_bytes(bytes.len());
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
            let out = analyze_text(ptr, bytes.len());
            let json = std::str::from_utf8(std::slice::from_raw_parts(out, result_len())).unwrap();
            assert!(json.starts_with("{\"words\":4,"), "{json}");
            assert!(json.contains("{\"word\":\"hello\",\"count\":2}"), "{json}");
            free_bytes(ptr, bytes.len());
        }
    }
}
