// Modified by Nandu Krishnan, 2026-12-14, English localisation.
use tinyasr::Word;

/// Appends new words to the accumulated string, strictly respecting `Word::join`.
pub fn append_words(out: &mut String, has_any: &mut bool, words: &[Word]) {
    for word in words {
        if *has_any && !word.join {
            out.push(' ');
        }
        out.push_str(&word.text);
        *has_any = true;
    }
}

/// Combines the pre-built committed prefix with the current open parts (`open + tail`).
pub fn compose_with_prefix(
    committed_prefix: &str,
    mut has_any: bool,
    open: &[Word],
    tail: &[Word],
) -> String {
    let mut out = String::with_capacity(committed_prefix.len() + 64);
    out.push_str(committed_prefix);
    append_words(&mut out, &mut has_any, open);
    append_words(&mut out, &mut has_any, tail);
    out
}

/// Joins a list of `tinyasr` words verbatim, strictly respecting `Word::join`.
pub fn format_transcript(committed: &[Word], open: &[Word], tail: &[Word]) -> String {
    let mut out = String::new();
    let mut has_any = false;
    append_words(&mut out, &mut has_any, committed);
    append_words(&mut out, &mut has_any, open);
    append_words(&mut out, &mut has_any, tail);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(text: &str, join: bool) -> Word {
        Word {
            text: text.to_string(),
            start: 0.0,
            end: 0.1,
            join,
        }
    }

    #[test]
    fn joins_committed_open_and_tail_preserving_punctuation_and_join_flag() {
        let committed = vec![w("Hello,", false), w("world!", false)];
        let open = vec![w("This", false), w("test", false)];
        let tail = vec![w("has", false), w("-no", true), w("glitches.", false)];

        let res = format_transcript(&committed, &open, &tail);
        assert_eq!(res, "Hello, world! This test has-no glitches.");
    }

    #[test]
    fn incremental_append_matches_full_format_transcript() {
        let c1 = vec![w("First", false), w("phrase.", false)];
        let c2 = vec![w("Second", false), w("-ish", true), w("part.", false)];
        let open = vec![w("Open", false)];
        let tail = vec![w("tail", false)];

        let mut prefix = String::new();
        let mut has_any = false;
        append_words(&mut prefix, &mut has_any, &c1);
        append_words(&mut prefix, &mut has_any, &c2);

        let incremental = compose_with_prefix(&prefix, has_any, &open, &tail);
        let all_committed: Vec<Word> = c1.into_iter().chain(c2).collect();
        let full = format_transcript(&all_committed, &open, &tail);
        assert_eq!(incremental, full);
    }

    #[test]
    fn handles_empty_slices() {
        assert_eq!(format_transcript(&[], &[], &[]), "");
        assert_eq!(format_transcript(&[], &[w("Hello", false)], &[]), "Hello");
    }

    #[test]
    fn empty_word_keeps_boundary_state() {
        let committed = [w("", false)];
        let open = [w("word", false)];
        let mut prefix = String::new();
        let mut has_any = false;
        append_words(&mut prefix, &mut has_any, &committed);
        assert_eq!(
            compose_with_prefix(&prefix, has_any, &open, &[]),
            format_transcript(&committed, &open, &[])
        );
    }
}
