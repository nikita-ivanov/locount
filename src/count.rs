use std::ops::Add;

use crate::Language;

enum LineType {
    Code,
    Comment,
    Empty,
}

#[derive(Debug)]
pub struct Counts {
    pub code: usize,
    pub comments: usize,
    pub empty: usize,
}

impl Counts {
    pub fn new(code: usize, comments: usize, empty: usize) -> Counts {
        Counts {
            code,
            comments,
            empty,
        }
    }

    pub fn empty() -> Counts {
        Counts::new(0, 0, 0)
    }

    pub fn total(&self) -> usize {
        self.code + self.comments + self.empty
    }

    pub fn add(&self, other: &Counts) -> Counts {
        Counts {
            code: self.code + other.code,
            comments: self.comments + other.comments,
            empty: self.empty + other.empty,
        }
    }
}

impl Add for Counts {
    type Output = Counts;

    fn add(self, rhs: Self) -> Self::Output {
        Counts {
            code: self.code + rhs.code,
            comments: self.comments + rhs.comments,
            empty: self.empty + rhs.empty,
        }
    }
}

#[derive(Debug, Clone)]
enum State {
    Code,
    CommentBlock,
}

fn is_comment(line: &str, comment_strings: &[&str]) -> bool {
    comment_strings
        .iter()
        .any(|comment| line.starts_with(comment))
}

fn scan_line_exact(
    state: &State,
    line: &str,
    comment_strings: &[&str],
    block_comment: Option<(&str, &str)>,
) -> (State, LineType) {
    let line = line.trim();

    if line.is_empty() {
        return (State::Code, LineType::Empty);
    }

    let mut saw_code = false;
    let mut state = state.clone();

    let mut i = 0;
    'outer: while i < line.len() {
        let rest = &line[i..];

        match state {
            State::Code => {
                for comment in comment_strings {
                    if rest.starts_with(comment) {
                        break 'outer;
                    }
                }

                let char_length = rest
                    .chars()
                    .next()
                    .expect("rest non empty since i < line.len()")
                    .len_utf8();

                if let Some(block) = block_comment {
                    if rest.starts_with(block.0) {
                        state = State::CommentBlock;
                        i += block.0.len();
                    } else {
                        saw_code = true;
                        i += char_length;
                    }
                } else {
                    saw_code = true;
                    i += char_length;
                }
            }
            State::CommentBlock => {
                let block = block_comment.expect("We are in block code");

                if rest.starts_with(block.1) {
                    state = State::Code;
                    i += block.1.len();
                } else {
                    i += rest.chars().next().unwrap().len_utf8();
                }
            }
        }
    }

    if saw_code {
        (state, LineType::Code)
    } else {
        (state, LineType::Comment)
    }
}

fn scan_line_fast(
    state: &State,
    line: &str,
    comment_strings: &[&str],
    block_comment: Option<(&str, &str)>,
) -> (State, LineType) {
    let line_trimmed = line.trim();

    if line_trimmed.is_empty() || line_trimmed == "\n" || line_trimmed == "\r\n" {
        return (State::Code, LineType::Empty);
    }

    match state {
        State::Code => {
            if is_comment(line_trimmed, comment_strings) {
                return (State::Code, LineType::Comment);
            }

            if let Some(block) = block_comment {
                if line_trimmed.starts_with(block.0) {
                    // we might exit block comment same line, in this case we are back to State::Code
                    if line_trimmed.contains(block.1) {
                        return (State::Code, LineType::Comment);
                    }

                    return (State::CommentBlock, LineType::Comment);
                }

                // this is when the line is code but then has opening block comment;
                // we still count it as code but change the state to block comment
                if line_trimmed.contains(block.0) {
                    // we might exit block comment same line, in case we are back to State::Code
                    if line_trimmed.contains(block.1) {
                        return (State::Code, LineType::Comment);
                    }
                    return (State::CommentBlock, LineType::Code);
                }

                (State::Code, LineType::Code)
            } else {
                (State::Code, LineType::Code)
            }
        }
        State::CommentBlock => {
            let block =
                block_comment.expect("We must have block_comment if we are in comment block");

            if line_trimmed.contains(block.1) {
                (State::Code, LineType::Comment)
            } else {
                (State::CommentBlock, LineType::Comment)
            }
        }
    }
}

pub fn count_lines_fast(contents: &str, lang: &Language) -> Counts {
    let mut state = State::Code;

    let mut code: usize = 0;
    let mut comments: usize = 0;
    let mut empty: usize = 0;

    for line in str::lines(contents) {
        let (s, line_type) = scan_line_fast(&state, line, lang.comments, lang.block_comments);
        state = s;

        match line_type {
            LineType::Code => code += 1,
            LineType::Comment => comments += 1,
            LineType::Empty => empty += 1,
        }
    }

    Counts::new(code, comments, empty)
}

pub fn count_lines_exact(contents: &str, lang: &Language) -> Counts {
    let mut state = State::Code;

    let mut code: usize = 0;
    let mut comments: usize = 0;
    let mut empty: usize = 0;

    for line in str::lines(contents) {
        let (s, line_type) = scan_line_exact(&state, line, lang.comments, lang.block_comments);
        state = s;

        match line_type {
            LineType::Code => code += 1,
            LineType::Comment => comments += 1,
            LineType::Empty => empty += 1,
        }
    }

    Counts::new(code, comments, empty)
}

#[cfg(test)]
mod tests {
    use crate::count::{Language, count_lines_exact, count_lines_fast};

    #[test]
    fn test_count_lines_rust() {
        let code = "use std;

            // function that does something
            // useful
            pub fn hello() {
                do something
                do something else // chicky comment
            }";

        let lang = Language::new(&["//"], None);

        let counts_fast = count_lines_fast(code, &lang);
        let counts_exact = count_lines_exact(code, &lang);

        assert_eq!(counts_exact.code, counts_fast.code);
        assert_eq!(counts_exact.comments, counts_fast.comments);
        assert_eq!(counts_exact.empty, counts_fast.empty);
        assert_eq!(counts_exact.total(), counts_fast.total());

        assert_eq!(counts_exact.code, 5);
        assert_eq!(counts_exact.comments, 2);
        assert_eq!(counts_exact.empty, 1);
        assert_eq!(counts_exact.total(), 8);
    }

    #[test]
    fn test_count_lines_js() {
        let code = "
            // function that does something
            function add(a, b) {
                return a + b;
            }

            /* this is
            standard block comment
            */
            let sum = add;

            /* this block comment ends same line */
            function average(a, b, fn) {
                return fn(a, b) / 2;
            }

            function average(a, b, fn) {
                return fn(a, b) / 2;
            }

            let result = average(10, 20, sum); /* chicky
            block
            comment */

            console.log(result);";

        let lang = Language::new(&["//"], Some(("/*", "*/")));

        let counts_exact = count_lines_exact(code, &lang);
        let counts_fast = count_lines_fast(code, &lang);

        assert_eq!(counts_exact.code, counts_fast.code);
        assert_eq!(counts_exact.comments, counts_fast.comments);
        assert_eq!(counts_exact.empty, counts_fast.empty);
        assert_eq!(counts_exact.total(), counts_fast.total());

        assert_eq!(counts_exact.code, 12);
        // note the block comment that starts with "/* chicky" does not count towards comments
        // because we treat this line as code
        assert_eq!(counts_exact.comments, 7);
        assert_eq!(counts_exact.empty, 6);
        assert_eq!(counts_exact.total(), 25);
    }

    #[test]
    fn test_count_lines_exact_vs_fast() {
        let code = "
            // function that does something
            function add(a, b) {
                return a + b;
            }

            /* this is
            standard block comment
            */
            let sum = add;

            /* this block comment ends same line */
            function average(a, b, fn) {
                return fn(a, b) / 2;
            }

            function average(a, b, fn) {
                return fn(a, b) / 2;
            }

            let result = average(10, 20, sum); /* chicky
            block
            comment */

            /*there is code next to this block comment*/ console.log(result);

            console.log('done');";

        let lang = Language::new(&["//"], Some(("/*", "*/")));

        let counts_exact = count_lines_exact(code, &lang);
        let counts_fast = count_lines_fast(code, &lang);

        assert_eq!(counts_exact.code, 13);
        // note the block comment that starts with "/* chicky" does not count towards comments
        // because we treat this line as code
        assert_eq!(counts_exact.comments, 7);
        assert_eq!(counts_exact.empty, 7);
        assert_eq!(counts_exact.total(), 27);

        // counts_fast will not treat the last like as code, hence it has 1 less code and 1 more comment
        assert_eq!(counts_fast.code, 12);
        assert_eq!(counts_fast.comments, 8);
        assert_eq!(counts_fast.empty, 7);
        assert_eq!(counts_fast.total(), 27);
    }
}
