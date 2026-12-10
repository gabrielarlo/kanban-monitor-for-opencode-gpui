use serde::{Deserialize, Serialize};

pub const COLUMNS: [&str; 6] = [
    "Backlog",
    "Planned",
    "Challenged",
    "In Progress",
    "Review",
    "Done",
];

pub fn next_agent_for(state: &str) -> Option<&'static str> {
    match state {
        "Backlog" => Some("kanban-planner"),
        "Planned" => Some("kanban-challenger"),
        "Challenged" | "In Progress" => Some("kanban-editor"),
        "Review" => Some("kanban-reviewer"),
        _ => None,
    }
}

pub fn short_agent(agent: &str) -> &'static str {
    match agent {
        "kanban-planner" => "Planner",
        "kanban-challenger" => "Challenger",
        "kanban-editor" => "Editor",
        "kanban-reviewer" => "Reviewer",
        _ => "Agent",
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct ProjectEntry {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub directory: String,
    #[serde(default)]
    pub board: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ProjectsFile {
    #[serde(default)]
    pub projects: Vec<ProjectEntry>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct SessionEntry {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub updated: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct SessionProject {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub sessions: Vec<SessionEntry>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct SessionsFile {
    #[serde(default)]
    pub projects: Vec<SessionProject>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct AcItem {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub done: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Question {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub text: String,
    #[serde(default, rename = "type")]
    pub question_type: Option<String>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub answered: bool,
    #[serde(default)]
    pub answer: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub state: String,
    #[serde(rename = "type")]
    pub task_type: Option<String>,
    pub goal: Option<String>,
    pub owner_chain: Option<String>,
    pub agent: Option<String>,
    pub ac: Vec<AcItem>,
    pub blocked_by: Vec<String>,
    pub trigger: Option<String>,
    pub hold: Option<String>,
    pub model: Option<String>,
    pub archived: bool,
    pub synced: bool,
    pub updated_at: Option<String>,
    pub picked_up_at: Option<String>,
    pub first_challenged_at: Option<String>,
    pub done_at: Option<String>,
    pub picked_up_by: Option<String>,
    pub first_challenged_by: Option<String>,
    pub questions: Vec<Question>,
    pub pending: bool,
    pub waiting_since: Option<String>,
    pub steer: Option<String>,
    pub steer_history: Vec<String>,
    pub verdict: Option<String>,
    pub review: Option<String>,
    pub plan: Option<String>,
    pub impl_notes: Option<String>,
    pub done: Option<String>,
    pub planner_runs: u32,
    pub challenger_runs: u32,
    pub auto_rounds: u32,
    pub last: Option<String>,
    pub attachments_purge_at: Option<String>,
}

impl Task {
    pub fn ac_done(&self) -> usize {
        self.ac.iter().filter(|a| a.done).count()
    }

    pub fn open_questions(&self) -> usize {
        self.questions.iter().filter(|q| !q.answered).count()
    }

    pub fn next_agent(&self) -> Option<&'static str> {
        if self.trigger.is_some() {
            None
        } else {
            next_agent_for(&self.state)
        }
    }

    pub fn is_archived_done(&self) -> bool {
        self.archived && self.state == "Done"
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Agent {
    pub id: String,
    pub name: String,
    pub status: String,
    pub task: Option<String>,
    pub last_action: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Board {
    pub updated: Option<String>,
    pub columns: Vec<String>,
    pub max_auto_rounds: u32,
    pub tasks: Vec<Task>,
    pub agents: Vec<Agent>,
}

impl Board {
    /// Counts non-archived tasks per state in `COLUMNS` order.
    pub fn state_counts(&self) -> [usize; 6] {
        let mut counts = [0usize; 6];
        for task in &self.tasks {
            if task.archived {
                continue;
            }
            if let Some(index) = COLUMNS.iter().position(|c| *c == task.state.as_str()) {
                counts[index] += 1;
            }
        }
        counts
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct BoardResponse {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub local: bool,
    #[serde(default)]
    pub board: Board,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct SpecsResponse {
    #[serde(default)]
    pub project: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub exists: bool,
    #[serde(default)]
    pub content: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ModelList {
    #[serde(default)]
    pub defaults: Vec<String>,
    #[serde(default)]
    pub selected: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BoardSettings {
    pub synced_retention_days: i64,
    pub attachment_retention_days: i64,
    pub ticket_prefix: String,
    pub selected_model: String,
    pub favorite_models: Vec<String>,
    pub recent_models: Vec<String>,
    pub deleted_archived_count: i64,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct SweepStatus {
    #[serde(default)]
    pub interval: u64,
    #[serde(default)]
    pub last_run: Option<String>,
    #[serde(default)]
    pub next_in: Option<u64>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SearchHit {
    pub id: String,
    pub title: String,
    pub goal: Option<String>,
    pub state: String,
    pub score: Option<f64>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct SearchResponse {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub results: Vec<SearchHit>,
}

/// One poll tick worth of data.
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub projects: Vec<ProjectEntry>,
    pub sessions: Vec<SessionProject>,
    pub board: Option<Board>,
    pub sweep: Option<SweepStatus>,
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOARD_FIXTURE: &str = r#"{
      "updated": "2026-12-10T10:21:59Z",
      "columns": ["Backlog","Planned","Challenged","In Progress","Review","Done"],
      "maxAutoRounds": 12,
      "tasks": [
        {"id":"T-000001","title":"One","state":"Backlog","type":"FEAT","goal":"g",
         "ac":[{"text":"a","done":true},{"text":"b","done":false}],"blockedBy":[],
         "trigger":null,"hold":null,"model":null,"archived":false,"synced":false,
         "questions":[{"id":"Q1","text":"?","type":"text","options":[],"answered":false}],
         "pending":true,"autoRounds":2,"last":"planner"},
        {"id":"T-000002","title":"Two","state":"Review","type":"BUG",
         "ac":[],"blockedBy":["T-000001"],"archived":false,"synced":true,
         "questions":[],"pending":false,"autoRounds":12}
      ],
      "agents": [{"id":"kanban-planner","name":"Planner","status":"working","task":"T-000001","lastAction":"planning"}]
    }"#;

    #[test]
    fn parses_board_payload_with_null_fields() {
        let board: Board = serde_json::from_str(BOARD_FIXTURE).unwrap();
        assert_eq!(board.columns.len(), 6);
        assert_eq!(board.tasks.len(), 2);
        assert_eq!(board.tasks[0].id, "T-000001");
        assert_eq!(board.tasks[0].ac_done(), 1);
        assert_eq!(board.tasks[0].open_questions(), 1);
        assert_eq!(board.tasks[0].task_type.as_deref(), Some("FEAT"));
        assert_eq!(board.tasks[1].blocked_by, vec!["T-000001"]);
        assert_eq!(board.agents[0].status, "working");
    }

    #[test]
    fn next_agent_mapping_never_skips_a_column() {
        assert_eq!(next_agent_for("Backlog"), Some("kanban-planner"));
        assert_eq!(next_agent_for("Planned"), Some("kanban-challenger"));
        assert_eq!(next_agent_for("Challenged"), Some("kanban-editor"));
        assert_eq!(next_agent_for("In Progress"), Some("kanban-editor"));
        assert_eq!(next_agent_for("Review"), Some("kanban-reviewer"));
        assert_eq!(next_agent_for("Done"), None);
    }

    #[test]
    fn board_state_counts_ignores_archived_and_unknown() {
        let board: Board = serde_json::from_str(
            r#"{
              "updated": null,
              "columns": ["Backlog","Planned","Challenged","In Progress","Review","Done"],
              "maxAutoRounds": 12,
              "tasks": [
                {"id":"T-1","title":"a","state":"Backlog","ac":[],"blockedBy":[],"questions":[]},
                {"id":"T-2","title":"b","state":"Backlog","ac":[],"blockedBy":[],"questions":[]},
                {"id":"T-3","title":"c","state":"Review","ac":[],"blockedBy":[],"questions":[]},
                {"id":"T-4","title":"d","state":"Done","archived":true,"ac":[],"blockedBy":[],"questions":[]},
                {"id":"T-5","title":"e","state":"Unknown","ac":[],"blockedBy":[],"questions":[]}
              ],
              "agents": []
            }"#,
        )
        .unwrap();
        assert_eq!(board.state_counts(), [2, 0, 0, 0, 1, 0]);
    }
}
