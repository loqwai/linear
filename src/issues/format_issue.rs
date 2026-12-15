use super::issue::DetailedIssue;

pub(crate) struct Sections {
    pub(crate) description: bool,
    pub(crate) links: bool,
    pub(crate) comments: bool,
}

pub(crate) fn format_issue(issue: &DetailedIssue, sections: &Sections) -> String {
    let mut parts = vec![format!("[{}] {}", issue.identifier, issue.title)];
    if sections.description {
        parts.push(issue.description.clone());
    }
    if sections.links && !issue.links.is_empty() {
        let links: Vec<String> = issue
            .links
            .iter()
            .map(|link| format!("- [{}]({})", link.title, link.url))
            .collect();
        parts.push(format!("Links\n=====\n{}", links.join("\n")));
    }
    if sections.comments && !issue.comments.is_empty() {
        let mut comments: Vec<_> = issue.comments.iter().collect();
        comments.sort_by(|a, b| a.created_at.cmp(&b.created_at));
        parts.push("Comments\n========".to_string());
        for comment in comments {
            let header = match &comment.author {
                Some(author) => format!("{} ({})", author, comment.created_at),
                None => format!("({})", comment.created_at),
            };
            parts.push(format!("{}:\n{}", header, comment.body));
        }
    }
    parts.join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::super::issue::{Comment, Link};
    use super::*;

    fn issue() -> DetailedIssue {
        DetailedIssue {
            identifier: "A-1".to_string(),
            title: "Title".to_string(),
            url: "url".to_string(),
            description: "Description".to_string(),
            links: vec![
                Link {
                    title: "PR".to_string(),
                    url: "https://github.com/pr/1".to_string(),
                },
                Link {
                    title: "Doc".to_string(),
                    url: "https://docs/1".to_string(),
                },
            ],
            comments: vec![
                Comment {
                    author: None,
                    created_at: "2026-01-02T00:00:00.000Z".to_string(),
                    body: "Second".to_string(),
                },
                Comment {
                    author: Some("Alice".to_string()),
                    created_at: "2026-01-01T00:00:00.000Z".to_string(),
                    body: "First".to_string(),
                },
            ],
        }
    }

    mod when_no_sections_are_requested {
        use super::*;

        fn result() -> String {
            format_issue(
                &issue(),
                &Sections {
                    description: false,
                    links: false,
                    comments: false,
                },
            )
        }

        #[test]
        fn it_prints_only_the_title() {
            assert_eq!(result(), "[A-1] Title");
        }
    }

    mod when_the_description_is_requested {
        use super::*;

        fn result() -> String {
            format_issue(
                &issue(),
                &Sections {
                    description: true,
                    links: false,
                    comments: false,
                },
            )
        }

        #[test]
        fn it_prints_the_title_then_the_description() {
            assert_eq!(result(), "[A-1] Title\n\nDescription");
        }
    }

    mod when_links_are_requested {
        use super::*;

        fn result() -> String {
            format_issue(
                &issue(),
                &Sections {
                    description: false,
                    links: true,
                    comments: false,
                },
            )
        }

        #[test]
        fn it_prints_the_title_then_the_links() {
            assert_eq!(
                result(),
                "[A-1] Title\n\nLinks\n=====\n- [PR](https://github.com/pr/1)\n- [Doc](https://docs/1)"
            );
        }
    }

    mod when_comments_are_requested {
        use super::*;

        fn result() -> String {
            format_issue(
                &issue(),
                &Sections {
                    description: false,
                    links: false,
                    comments: true,
                },
            )
        }

        #[test]
        fn it_prints_the_title_then_the_comments_oldest_first() {
            assert_eq!(
                result(),
                "[A-1] Title\n\nComments\n========\n\nAlice (2026-01-01T00:00:00.000Z):\nFirst\n\n(2026-01-02T00:00:00.000Z):\nSecond"
            );
        }
    }

    mod when_all_sections_are_requested {
        use super::*;

        fn result() -> String {
            format_issue(
                &issue(),
                &Sections {
                    description: true,
                    links: true,
                    comments: true,
                },
            )
        }

        #[test]
        fn it_prints_title_description_links_then_comments() {
            assert_eq!(
                result(),
                "[A-1] Title\n\nDescription\n\nLinks\n=====\n- [PR](https://github.com/pr/1)\n- [Doc](https://docs/1)\n\nComments\n========\n\nAlice (2026-01-01T00:00:00.000Z):\nFirst\n\n(2026-01-02T00:00:00.000Z):\nSecond"
            );
        }
    }

    mod when_links_and_comments_are_requested_but_there_are_none {
        use super::*;

        fn result() -> String {
            let mut issue = issue();
            issue.links = vec![];
            issue.comments = vec![];
            format_issue(
                &issue,
                &Sections {
                    description: false,
                    links: true,
                    comments: true,
                },
            )
        }

        #[test]
        fn it_prints_only_the_title() {
            assert_eq!(result(), "[A-1] Title");
        }
    }
}
