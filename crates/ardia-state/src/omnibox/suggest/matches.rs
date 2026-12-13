use super::{Candidate, Query};

#[derive(Clone, Debug)]
pub(super) struct MatchFilter {
    segments: u64,
    words: u64,
    url_pairs: u64,
    title_pairs: u64,
    first_url: Option<u8>,
    first_title: Option<u8>,
}

fn bit(byte: u8) -> u64 {
    1 << (byte & 63)
}

fn initial(byte: u8) -> u64 {
    if byte.is_ascii_digit() {
        1 << (byte - b'0')
    } else if byte.is_ascii_lowercase() {
        1 << (byte - b'a' + 10)
    } else {
        0
    }
}

fn pairs(text: &[u8]) -> u64 {
    text.windows(2).fold(0, |mask, pair| {
        mask | bit(pair[0].wrapping_mul(31).wrapping_add(pair[1]))
    })
}

impl MatchFilter {
    pub(super) fn new(c: &Candidate) -> Self {
        let shown = c.shown.lower.as_bytes();
        let title = c.title_lower.as_bytes();
        let segments = shown
            .windows(2)
            .filter(|p| matches!(p[0], b'.' | b'/'))
            .fold(0, |mask, p| mask | initial(p[1]));
        let words = c
            .title_words
            .as_bytes()
            .windows(2)
            .filter(|p| p[0] == b' ')
            .fold(0, |mask, p| mask | initial(p[1]));
        Self {
            segments,
            words,
            url_pairs: pairs(shown),
            title_pairs: pairs(title),
            first_url: shown.first().copied(),
            first_title: title.first().copied(),
        }
    }
}

pub(super) enum QueryFilter {
    Initial(u8),
    Pairs(u64),
}

impl QueryFilter {
    pub(super) fn new(query: &Query) -> Self {
        match query.q_finder.needle() {
            [first] if query.word => Self::Initial(*first),
            _ => Self::Pairs(pairs(query.needle.needle())),
        }
    }

    pub(super) fn score(&self, filter: &MatchFilter, query: &Query, c: &Candidate) -> f64 {
        match *self {
            Self::Initial(first) => {
                let url = if filter.first_url == Some(first) {
                    100.0
                } else if filter.segments & initial(first) != 0 {
                    60.0
                } else {
                    0.0
                };
                let title = if filter.first_title == Some(first) {
                    40.0
                } else if filter.words & initial(first) != 0 {
                    20.0
                } else {
                    0.0
                };
                url + title
            }
            Self::Pairs(mask) => {
                let url = filter.url_pairs & mask == mask;
                let title = filter.title_pairs & mask == mask;
                if !url && !title {
                    0.0
                } else if query.tokens.len() == 1 {
                    query.score_word(c, url, title)
                } else {
                    query.score_words(c)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtered_scores_match_full_scoring_for_every_initial_and_token_shape() {
        for (url, title) in [
            (
                "https://www.rust-lang.org/a9/path#abc",
                "Rust 0123456789 élan",
            ),
            ("https://xn--mnchen-3ya.de/Ö/3", "Kelvin İSTANBUL"),
            ("https://example.net/9.abc/", "π abc/123-foo"),
            ("about:blank", ""),
            ("https://🦀.example/hi there", "Case\nwith spaces"),
        ] {
            let c = Candidate::new(url, title, None);
            let filter = MatchFilter::new(&c);
            for q in ('a'..='z').chain('0'..='9').map(|ch| ch.to_string()).chain(
                [
                    "", "abc", "ü", "9.", "a9 path", "rust 01", "12 foo", "?", "/", " ",
                    "hi there", "🦀", "rust", "example", "0123", "k", "3", "www", "foo",
                ]
                .map(str::to_owned),
            ) {
                let query = Query::new(&q);
                assert_eq!(
                    QueryFilter::new(&query).score(&filter, &query, &c),
                    query.score(&c),
                    "{url} {q}"
                );
            }
        }
    }
}
