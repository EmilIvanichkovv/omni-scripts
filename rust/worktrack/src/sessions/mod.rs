//! Claude Code session model and linking (spec 6). CONTRACT types; behaviour owned by the
//! sessions agent.

pub mod hook;
pub mod ingest;
pub mod link;
pub mod resume;
pub mod summarize;
pub mod workdirs;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SummaryStatus {
    /// Below turn threshold or summaries disabled.
    None,
    Queued,
    Done,
    Failed,
}

impl SummaryStatus {
    /// The `sessions.summary_status` value; the SQL writes these as literals.
    #[allow(dead_code)]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Queued => "queued",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }
    pub fn parse(s: &str) -> Self {
        match s {
            "queued" => Self::Queued,
            "done" => Self::Done,
            "failed" => Self::Failed,
            _ => Self::None,
        }
    }
}

/// Validated output of the summarizer (spec 6.4).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionSummary {
    pub title: String,
    pub summary: String,
    #[serde(default)]
    pub done: Vec<String>,
    #[serde(default)]
    pub unfinished: Vec<String>,
    #[serde(default)]
    pub todos: Vec<String>,
    #[serde(default)]
    pub blockers: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionLink {
    pub repo_id: String,
    pub branch: String,
}

/// A worktree a session worked in besides its own (edits, `cd`, `git -C`; see
/// [`link`]): the reason for a link that no `gitBranch` in the transcript explains.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkedIn {
    /// Worktree root.
    pub path: String,
    pub repo_id: String,
    /// The worktree's branch when worktrack linked the session to it.
    pub branch: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub cwd: Option<String>,
    pub transcript_path: Option<String>,
    pub title: Option<String>,
    pub started_at: Option<i64>,
    pub last_activity_at: Option<i64>,
    pub ended_at: Option<i64>,
    pub end_reason: Option<String>,
    pub user_turns: u32,
    pub branches: Vec<String>,
    pub files_touched: Vec<String>,
    pub explicit_todos: Vec<String>,
    pub summary_status: SummaryStatus,
    pub summary: Option<SessionSummary>,
    pub summarized_at: Option<i64>,
    /// Every link: the session's own branches and the worktrees it worked in.
    pub links: Vec<SessionLink>,
    /// The links that come from work in another worktree, with that worktree's path.
    #[serde(default)]
    pub worked_in: Vec<WorkedIn>,
    /// When the user hid the session (`d` in Sessions); see [`Session::is_hidden`].
    #[serde(default)]
    pub hidden_at: Option<i64>,
}

impl Session {
    /// Links that come from the session's own `cwd` and `gitBranch` values, not from work in
    /// another worktree.
    pub fn own_links(&self) -> impl Iterator<Item = &SessionLink> {
        self.links.iter().filter(|l| {
            !self
                .worked_in
                .iter()
                .any(|w| w.repo_id == l.repo_id && w.branch == l.branch)
        })
    }

    /// Activity within the last 5 minutes and not ended (spec 4.4 `session-live`).
    /// Hidden by the user and not active since: activity after `hidden_at` (the session was
    /// resumed) shows it again without touching the stored value.
    pub fn is_hidden(&self) -> bool {
        self.hidden_at.is_some_and(|h| {
            self.last_activity_at
                .or(self.started_at)
                .is_none_or(|t| t <= h)
        })
    }

    pub fn is_live(&self, now: i64) -> bool {
        self.ended_at.is_none() && self.last_activity_at.is_some_and(|t| now - t <= 300)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_until_new_activity() {
        let mut s = Session {
            id: "s".into(),
            cwd: None,
            transcript_path: None,
            title: None,
            started_at: Some(100),
            last_activity_at: Some(200),
            ended_at: None,
            end_reason: None,
            user_turns: 1,
            branches: vec![],
            files_touched: vec![],
            explicit_todos: vec![],
            summary_status: SummaryStatus::None,
            summary: None,
            summarized_at: None,
            links: vec![],
            worked_in: vec![],
            hidden_at: None,
        };
        assert!(!s.is_hidden());
        s.hidden_at = Some(200);
        assert!(s.is_hidden());
        // Resumed after it was hidden: listed again.
        s.last_activity_at = Some(201);
        assert!(!s.is_hidden());
    }
}
