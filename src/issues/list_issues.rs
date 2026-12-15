use crate::graphql_fetch::{graphql_fetch, GraphqlFetchError};
use derive_error::Error;
use graphql_client::{GraphQLQuery, Response};

use super::issue::Issue;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "src/schema.graphql",
    query_path = "src/issues/list.graphql",
    response_derives = "Debug"
)]
pub(crate) struct IssuesQuery;

impl From<&issues_query::IssuesQueryInProgressNodes> for Issue {
    fn from(value: &issues_query::IssuesQueryInProgressNodes) -> Self {
        Self {
            identifier: value.identifier.clone(),
            title: value.title.clone(),
            url: value.url.clone(),
            sort_order: value.sort_order.clone(),
            description: value.description.clone().unwrap_or("".to_string()),
            labels: value.labels.nodes.iter().map(|l| l.name.clone()).collect(),
        }
    }
}

pub(crate) struct Issues {
    pub(crate) in_progress: Vec<Issue>,
    pub(crate) todo: Vec<Issue>,
}

#[derive(Debug, Error)]
pub(crate) enum FetchError {
    GraphqlFetchError(GraphqlFetchError),
    NoDataError,
}

fn filter_by_label(issues: Vec<Issue>, label: &Option<String>) -> Vec<Issue> {
    let Some(label) = label else {
        return issues;
    };
    issues
        .into_iter()
        .filter(|issue| issue.labels.contains(label))
        .collect()
}

pub(crate) fn list(
    api_key: &str,
    team_name: &str,
    label: &Option<String>,
) -> Result<Issues, FetchError> {
    let request_body = IssuesQuery::build_query(issues_query::Variables {
        team_name: team_name.to_string(),
    });
    let response: Response<issues_query::ResponseData> = graphql_fetch(api_key, &request_body)?;
    let data = response.data.ok_or(FetchError::NoDataError)?;

    let in_progress = filter_by_label(
        data.in_progress.nodes.iter().map(Issue::from).collect(),
        label,
    );
    let mut todo = filter_by_label(data.todo.nodes.iter().map(Issue::from).collect(), label);
    todo.sort_by(|a, b| a.sort_order.partial_cmp(&b.sort_order).unwrap());

    return Ok(Issues { in_progress, todo });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn issue(identifier: &str, labels: &[&str]) -> Issue {
        Issue {
            identifier: identifier.to_string(),
            title: "title".to_string(),
            url: "url".to_string(),
            sort_order: 0.0,
            description: "".to_string(),
            labels: labels.iter().map(|l| l.to_string()).collect(),
        }
    }

    fn identifiers(issues: &[Issue]) -> Vec<String> {
        issues.iter().map(|i| i.identifier.clone()).collect()
    }

    mod when_filtering_by_a_label {
        use super::*;

        fn result() -> Vec<Issue> {
            filter_by_label(
                vec![issue("A-1", &["Bug"]), issue("A-2", &["Feature"])],
                &Some("Bug".to_string()),
            )
        }

        #[test]
        fn it_keeps_only_issues_with_that_label() {
            assert_eq!(identifiers(&result()), vec!["A-1"]);
        }
    }

    mod when_no_label_is_configured {
        use super::*;

        fn result() -> Vec<Issue> {
            filter_by_label(vec![issue("A-1", &["Bug"]), issue("A-2", &[])], &None)
        }

        #[test]
        fn it_keeps_all_issues() {
            assert_eq!(identifiers(&result()), vec!["A-1", "A-2"]);
        }
    }
}
