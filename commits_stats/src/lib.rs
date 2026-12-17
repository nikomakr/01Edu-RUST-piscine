use chrono::{DateTime, Datelike};
use json::JsonValue;
use std::collections::HashMap;

pub struct CommitData {
    pub login: Option<String>,
    pub date: String,
}

fn extract_commits(data: &JsonValue) -> Vec<CommitData> {
    data.members()
        .map(|commit| CommitData {
            login: commit["author"]["login"].as_str().map(String::from),
            date: commit["commit"]["author"]["date"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
        })
        .collect()
}

pub fn commits_per_week(data: &JsonValue) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for commit in extract_commits(data) {
        if let Ok(date) = DateTime::parse_from_rfc3339(&commit.date) {
            let week = date.iso_week();
            let key = format!("{}-W{}", week.year(), week.week());
            *counts.entry(key).or_insert(0) += 1;
        }
    }
    counts
}

pub fn commits_per_author(data: &JsonValue) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for commit in extract_commits(data) {
        if let Some(login) = commit.login {
            *counts.entry(login).or_insert(0) += 1;
        }
    }
    counts
}
