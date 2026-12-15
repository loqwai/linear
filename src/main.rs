extern crate derive_error;

mod config;
mod graphql_fetch;
mod issues;

use std::io::IsTerminal;

use clap::{Parser, Subcommand};
use config::{get_config, store_config};

#[derive(Debug, Parser)]
#[clap(name = "linear", version)]
struct Args {
    #[clap(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// list issues that are "In Progress" & "Todo"
    #[command(alias = "ls")]
    List,

    /// Move an issue to "In Progress", store it as current.
    /// If no issue identifier is provided, it will automatically select the top issue from the TODO list.
    #[command(alias = "d")]
    Dibs {
        /// The identifier of the issue to claim
        identifier: Option<String>,
        /// Whether to print the description of the issue when claiming it
        #[arg(short, long)]
        description: bool,
    },

    /// Actions for interacting with the current issue.
    #[command(alias = "c")]
    Current {
        #[clap(subcommand)]
        command: Option<CurrentCommand>,

        /// Whether to print the description of the issue when showing it
        #[arg(short, long)]
        description: bool,
        /// Whether to print the links attached to the issue when showing it
        #[arg(short, long)]
        links: bool,
        /// Whether to print the comments on the issue when showing it
        #[arg(short, long)]
        comments: bool,
    },

    /// Generate the markdown for any issue
    #[command(alias = "md")]
    Markdown { identifier: String },

    /// Show the title of any issue
    #[command(alias = "s")]
    Show {
        /// The identifier of the issue to show
        identifier: String,
        /// Whether to print the description of the issue when showing it
        #[arg(short, long)]
        description: bool,
        /// Whether to print the links attached to the issue when showing it
        #[arg(short, long)]
        links: bool,
        /// Whether to print the comments on the issue when showing it
        #[arg(short, long)]
        comments: bool,
    },
}

#[derive(Debug, Subcommand)]
enum CurrentCommand {
    /// Show the current issue
    #[command(alias = "s")]
    Show {
        /// Include the description of the issue when printing the issue
        #[arg(short, long)]
        description: bool,
        /// Include the links attached to the issue when printing the issue
        #[arg(short, long)]
        links: bool,
        /// Include the comments on the issue when printing the issue
        #[arg(short, long)]
        comments: bool,
    },
    // /// Move the current issue to "Done"
    // Done,
    /// Move the current issue to "Blocked by Review"
    #[command(alias = "r")]
    Review,
    // /// Move the current issue to "In Progress"
    // Progress,
    // /// Move the current issue to "Todo"
    // Todo,
    /// Print the current issue's url
    #[command(alias = "u")]
    Url,

    /// Print a markdown link to the current issue
    #[command(alias = "md")]
    Markdown,
}

fn main() {
    let config = config::get_config().expect("Unable to get config");
    let api_key = config.api_key;
    let team_name = config.team_name;
    let current_issue_identifier = config.current_issue;
    let label = config.label;

    let args = Args::parse();
    match args.command {
        Command::List => list_issues(&api_key, &team_name, &label),
        Command::Dibs {
            identifier,
            description: print_description,
        } => {
            let identifier = identifier.unwrap_or_else(|| {
                issues::list(&api_key, &team_name, &label)
                    .expect("Failed to fetch issues")
                    .todo
                    .first()
                    .expect("No issues in todo")
                    .identifier
                    .clone()
            });
            claim_issue(&api_key, &team_name, &identifier);
            current_issue(
                &api_key,
                &team_name,
                &Some(identifier),
                &issues::Sections {
                    description: print_description,
                    links: false,
                    comments: false,
                },
            )
        }
        Command::Current {
            command,
            description,
            links,
            comments,
        } => match command {
            Some(subcommand) => match subcommand {
                CurrentCommand::Show {
                    description,
                    links,
                    comments,
                } => current_issue(
                    &api_key,
                    &team_name,
                    &current_issue_identifier,
                    &issues::Sections {
                        description,
                        links,
                        comments,
                    },
                ),
                CurrentCommand::Review => {
                    move_issue_to_review(&api_key, &team_name, &current_issue_identifier)
                }
                CurrentCommand::Url => {
                    print_current_issue_url(&api_key, &team_name, &current_issue_identifier)
                }
                CurrentCommand::Markdown => print_current_issue_markdown_url(
                    &api_key,
                    &team_name,
                    &current_issue_identifier,
                ),
            },
            None => current_issue(
                &api_key,
                &team_name,
                &current_issue_identifier,
                &issues::Sections {
                    description,
                    links,
                    comments,
                },
            ),
        },
        Command::Markdown { identifier } => {
            print_current_issue_markdown_url(&api_key, &team_name, &Some(identifier))
        }
        Command::Show {
            identifier,
            description,
            links,
            comments,
        } => print_current_issue_title(
            &api_key,
            &team_name,
            &identifier,
            &issues::Sections {
                description,
                links,
                comments,
            },
        ),
    }
}

fn list_issues(api_key: &str, team_name: &str, label: &Option<String>) {
    let issues = issues::list(api_key, team_name, label).expect("Failed to fetch issues");

    println!("In Progress");
    println!("===========");
    for issue in issues.in_progress {
        println!("[{}] {}", issue.identifier, issue.title);
    }

    println!("\n");
    println!("Todo");
    println!("====");
    for issue in issues.todo {
        println!("[{}] {}", issue.identifier, issue.title);
    }
}

fn claim_issue(api_key: &str, team_name: &str, identifier: &str) {
    let mut config = get_config().expect("Failed to get config for claim issue");

    issues::claim(api_key, team_name, identifier).expect("Failed to claim issue");
    config.current_issue = Some(identifier.to_string());
    store_config(&config).expect("Failed to store current issue in config");
}

fn current_issue(
    api_key: &str,
    team_name: &str,
    current_issue_identifier: &Option<String>,
    sections: &issues::Sections,
) {
    let current_issue_identifier = current_issue_identifier.clone().expect("No current issue identifier in config.toml. Use `linear claim <identifier>` or set it in the config manually");
    print_current_issue_title(api_key, team_name, &current_issue_identifier, sections);
}

fn move_issue_to_review(api_key: &str, team_name: &str, current_issue_identifier: &Option<String>) {
    let current_issue_identifier = current_issue_identifier.clone().expect("No current issue identifier in config.toml. Use `linear claim <identifier>` or set it in the config manually");

    issues::move_to_review(api_key, team_name, &current_issue_identifier)
        .expect("Failed to move issue to review");
}

fn print_current_issue_title(
    api_key: &str,
    team_name: &str,
    current_issue_identifier: &String,
    sections: &issues::Sections,
) {
    let issue = issues::get_by_identifier(&api_key, &team_name, &current_issue_identifier)
        .expect("Failed to fetch current issue info");

    output_single_line(issues::format_issue(&issue, sections));
}

fn print_current_issue_url(
    api_key: &str,
    team_name: &str,
    current_issue_identifier: &Option<String>,
) {
    let current_issue_identifier = current_issue_identifier.clone().expect("No current issue identifier in config.toml. Use `linear claim <identifier>` or set it in the config manually");

    let issue = issues::get_by_identifier(&api_key, &team_name, &current_issue_identifier)
        .expect("Failed to fetch current issue info");

    output_single_line(issue.url);
}

fn print_current_issue_markdown_url(
    api_key: &str,
    team_name: &str,
    current_issue_identifier: &Option<String>,
) {
    let current_issue_identifier = current_issue_identifier.clone().expect("No current issue identifier in config.toml. Use `linear claim <identifier>` or set it in the config manually");

    let issue = issues::get_by_identifier(&api_key, &team_name, &current_issue_identifier)
        .expect("Failed to fetch current issue info");

    output_single_line(format!(
        "[[{}] {}]({})",
        issue.identifier, issue.title, issue.url
    ));
}

/// Prints the line to stdout. If stdout is a terminal, appends a newline.
fn output_single_line(line: String) {
    if std::io::stdout().is_terminal() {
        println!("{}", line);
    } else {
        print!("{}", line);
    }
}
