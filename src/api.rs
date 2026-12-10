use crate::model::{
    BoardResponse, BoardSettings, ModelList, ProjectsFile, SearchResponse, SessionsFile,
    SpecsResponse, SweepStatus,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

#[derive(Debug)]
pub enum ApiError {
    Http { status: u16, message: String },
    Network(String),
    Decode(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApiError::Http { status, message } => write!(f, "HTTP {status}: {message}"),
            ApiError::Network(message) => write!(f, "network: {message}"),
            ApiError::Decode(message) => write!(f, "bad response: {message}"),
        }
    }
}

pub type Result<T> = std::result::Result<T, ApiError>;

/// Percent-encode a query value (RFC 3986 unreserved characters kept).
pub fn encode_query(value: &str) -> String {
    let mut out = String::new();
    for b in value.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[derive(Clone)]
pub struct Api {
    base: String,
    agent: ureq::Agent,
}

impl Api {
    pub fn new(base: &str) -> Self {
        Self {
            base: base.trim_end_matches('/').to_string(),
            agent: ureq::AgentBuilder::new()
                .timeout(Duration::from_secs(10))
                .build(),
        }
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    fn url(&self, path: &str, project: Option<&str>) -> String {
        let mut url = format!("{}{}", self.base, path);
        if let Some(project) = project.filter(|p| !p.is_empty()) {
            url.push_str(if url.contains('?') { "&" } else { "?" });
            url.push_str("project=");
            url.push_str(&encode_query(project));
        }
        url
    }

    fn request(&self, method: &str, url: &str, body: Option<Value>) -> Result<Value> {
        let request = match method {
            "GET" => self.agent.get(url),
            "POST" => self.agent.post(url),
            "PATCH" => self.agent.patch(url),
            "DELETE" => self.agent.delete(url),
            other => return Err(ApiError::Decode(format!("unsupported method {other}"))),
        };
        let response = match body {
            Some(body) => {
                let body = body.to_string();
                request
                    .set("Content-Type", "application/json")
                    .send_string(&body)
            }
            None => request.call(),
        };
        match response {
            Ok(response) => {
                let text = response
                    .into_string()
                    .map_err(|e| ApiError::Decode(e.to_string()))?;
                if text.trim().is_empty() {
                    Ok(Value::Null)
                } else {
                    serde_json::from_str(&text).map_err(|e| ApiError::Decode(e.to_string()))
                }
            }
            Err(ureq::Error::Status(status, response)) => {
                let text = response.into_string().unwrap_or_default();
                let message = serde_json::from_str::<Value>(&text)
                    .ok()
                    .and_then(|v| v.get("error").and_then(|e| e.as_str()).map(String::from))
                    .unwrap_or_else(|| {
                        if text.trim().is_empty() {
                            "request failed".to_string()
                        } else {
                            text
                        }
                    });
                Err(ApiError::Http { status, message })
            }
            Err(ureq::Error::Transport(transport)) => Err(ApiError::Network(transport.to_string())),
        }
    }

    fn typed<T: DeserializeOwned>(
        &self,
        method: &str,
        path: &str,
        project: Option<&str>,
        body: Option<Value>,
    ) -> Result<T> {
        let value = self.request(method, &self.url(path, project), body)?;
        serde_json::from_value(value).map_err(|e| ApiError::Decode(e.to_string()))
    }

    pub fn projects(&self) -> Result<ProjectsFile> {
        self.typed("GET", "/projects.json", None, None)
    }

    pub fn sessions(&self) -> Result<SessionsFile> {
        self.typed("GET", "/sessions.json", None, None)
    }

    pub fn board(&self, project: &str) -> Result<BoardResponse> {
        self.typed(
            "GET",
            &format!("/api/projects/{}/board", encode_query(project)),
            None,
            None,
        )
    }

    pub fn specs(&self, project: &str) -> Result<SpecsResponse> {
        self.typed(
            "GET",
            &format!("/api/projects/{}/specs", encode_query(project)),
            None,
            None,
        )
    }

    pub fn sweep_status(&self) -> Result<SweepStatus> {
        self.typed("GET", "/api/sweep-status", None, None)
    }

    pub fn models(&self) -> Result<ModelList> {
        self.typed("GET", "/api/models", None, None)
    }

    pub fn settings(&self, project: &str) -> Result<BoardSettings> {
        self.typed("GET", "/api/settings", Some(project), None)
    }

    pub fn save_settings(&self, project: &str, patch: Value) -> Result<BoardSettings> {
        self.typed("POST", "/api/settings", Some(project), Some(patch))
    }

    pub fn select_model(&self, project: &str, model: &str) -> Result<Value> {
        self.request(
            "POST",
            &self.url("/api/models", Some(project)),
            Some(json!({ "selected": model })),
        )
    }

    pub fn search(&self, project: &str, query: &str) -> Result<SearchResponse> {
        let path = format!("/api/tasks/search?q={}", encode_query(query));
        self.typed("GET", &path, Some(project), None)
    }

    pub fn create_task(
        &self,
        project: &str,
        title: &str,
        goal: &str,
        ac: &[String],
        blocked_by: &str,
    ) -> Result<Value> {
        self.request(
            "POST",
            &self.url("/api/tasks", Some(project)),
            Some(json!({
                "title": title,
                "goal": goal,
                "ac": ac,
                "blockedBy": blocked_by,
            })),
        )
    }

    pub fn trigger(&self, project: &str, task: &str, agent: &str) -> Result<Value> {
        self.request(
            "POST",
            &self.url(&format!("/api/tasks/{task}/trigger"), Some(project)),
            Some(json!({ "agent": agent })),
        )
    }

    pub fn cancel_trigger(&self, project: &str, task: &str) -> Result<Value> {
        self.request(
            "DELETE",
            &self.url(&format!("/api/tasks/{task}/trigger"), Some(project)),
            None,
        )
    }

    pub fn stop(&self, project: &str, task: &str) -> Result<Value> {
        self.request(
            "POST",
            &self.url(&format!("/api/tasks/{task}/stop"), Some(project)),
            None,
        )
    }

    pub fn restart(&self, project: &str, task: &str, prompt: Option<&str>) -> Result<Value> {
        let body = prompt.map(|prompt| json!({ "prompt": prompt }));
        self.request(
            "POST",
            &self.url(&format!("/api/tasks/{task}/restart"), Some(project)),
            body,
        )
    }

    pub fn sync(&self, project: &str, task: &str) -> Result<Value> {
        self.request(
            "POST",
            &self.url(&format!("/api/tasks/{task}/sync"), Some(project)),
            None,
        )
    }

    pub fn archive(&self, project: &str, task: &str) -> Result<Value> {
        self.request(
            "POST",
            &self.url(&format!("/api/tasks/{task}/archive"), Some(project)),
            None,
        )
    }

    pub fn delete_task(&self, project: &str, task: &str) -> Result<Value> {
        self.request(
            "DELETE",
            &self.url(&format!("/api/tasks/{task}"), Some(project)),
            None,
        )
    }

    pub fn answers(
        &self,
        project: &str,
        task: &str,
        answers: &BTreeMap<String, String>,
    ) -> Result<Value> {
        self.request(
            "POST",
            &self.url(&format!("/api/tasks/{task}/answers"), Some(project)),
            Some(json!({ "answers": answers })),
        )
    }

    pub fn steer(&self, project: &str, task: &str, prompt: &str) -> Result<Value> {
        self.request(
            "POST",
            &self.url(&format!("/api/tasks/{task}/steer"), Some(project)),
            Some(json!({ "prompt": prompt })),
        )
    }

    pub fn edit_task(
        &self,
        project: &str,
        task: &str,
        title: &str,
        goal: &str,
        ac: &[String],
        blocked_by: &str,
    ) -> Result<Value> {
        self.request(
            "POST",
            &self.url(&format!("/api/tasks/{task}/edit"), Some(project)),
            Some(json!({
                "title": title,
                "goal": goal,
                "ac": ac,
                "blockedBy": blocked_by,
            })),
        )
    }

    pub fn add_project(&self, directory: &str, name: &str, description: &str) -> Result<Value> {
        self.request(
            "POST",
            &self.url("/api/projects", None),
            Some(json!({
                "directory": directory,
                "name": name,
                "description": description,
            })),
        )
    }

    pub fn edit_project(&self, project: &str, name: &str, description: &str) -> Result<Value> {
        self.request(
            "PATCH",
            &self.url(&format!("/api/projects/{project}"), None),
            Some(json!({ "name": name, "description": description })),
        )
    }

    pub fn remove_project(&self, project: &str) -> Result<Value> {
        self.request(
            "DELETE",
            &self.url(&format!("/api/projects/{project}"), None),
            None,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;

    struct MockServer {
        base: String,
        requests: mpsc::Receiver<String>,
    }

    impl MockServer {
        fn start(status: u16, body: &'static str) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                for stream in listener.incoming() {
                    let Ok(mut stream) = stream else { break };
                    let mut reader = BufReader::new(stream.try_clone().unwrap());
                    let mut first = String::new();
                    reader.read_line(&mut first).unwrap();
                    let mut content_length = 0;
                    let mut line = String::new();
                    loop {
                        line.clear();
                        reader.read_line(&mut line).unwrap();
                        if line == "\r\n" || line.is_empty() {
                            break;
                        }
                        let lower = line.to_ascii_lowercase();
                        if let Some(v) = lower.strip_prefix("content-length:") {
                            content_length = v.trim().parse().unwrap_or(0);
                        }
                    }
                    let mut body_bytes = vec![0u8; content_length];
                    reader.read_exact(&mut body_bytes).ok();
                    let request = format!(
                        "{}{}",
                        first.trim_end(),
                        String::from_utf8_lossy(&body_bytes)
                    );
                    tx.send(request).ok();
                    let response = format!(
                        "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    stream.write_all(response.as_bytes()).ok();
                }
            });
            Self {
                base: format!("http://{addr}"),
                requests: rx,
            }
        }

        fn next_request(&self) -> String {
            self.requests
                .recv_timeout(Duration::from_secs(2))
                .expect("request")
        }
    }

    #[test]
    fn board_request_targets_project_board_endpoint() {
        let server = MockServer::start(
            200,
            r#"{"id":"proj","local":true,"board":{"columns":[],"tasks":[]}}"#,
        );
        let api = Api::new(&server.base);
        let board = api.board("proj").unwrap();
        assert_eq!(board.id, "proj");
        assert_eq!(
            server.next_request(),
            "GET /api/projects/proj/board HTTP/1.1"
        );
    }

    #[test]
    fn board_scoped_mutations_carry_project_query() {
        let server = MockServer::start(200, r#"{"id":"T-1","trigger":"kanban-planner"}"#);
        let api = Api::new(&server.base);
        api.trigger("proj", "T-1", "kanban-planner").unwrap();
        let request = server.next_request();
        assert!(
            request.starts_with("POST /api/tasks/T-1/trigger?project=proj HTTP/1.1"),
            "{request}"
        );
        assert!(request.contains(r#""agent":"kanban-planner""#), "{request}");
    }

    #[test]
    fn cancel_uses_delete_and_drops_the_query_when_no_project() {
        let server = MockServer::start(200, r#"{"id":"T-1","trigger":null}"#);
        let api = Api::new(&server.base);
        api.cancel_trigger("", "T-1").unwrap();
        assert_eq!(
            server.next_request(),
            "DELETE /api/tasks/T-1/trigger HTTP/1.1"
        );
    }

    #[test]
    fn answers_posts_the_answer_map() {
        let server = MockServer::start(200, r#"{"id":"T-1","answered":["Q1"]}"#);
        let api = Api::new(&server.base);
        let mut answers = BTreeMap::new();
        answers.insert("Q1".to_string(), "use a modal".to_string());
        api.answers("proj", "T-1", &answers).unwrap();
        let request = server.next_request();
        assert!(request.contains("/api/tasks/T-1/answers?project=proj"));
        assert!(
            request.contains(r#""answers":{"Q1":"use a modal"}"#),
            "{request}"
        );
    }

    #[test]
    fn server_error_body_is_decoded() {
        let server = MockServer::start(409, r#"{"error":"T-1 is blocked by T-2"}"#);
        let api = Api::new(&server.base);
        let err = api.trigger("proj", "T-1", "kanban-planner").unwrap_err();
        match err {
            ApiError::Http { status, message } => {
                assert_eq!(status, 409);
                assert_eq!(message, "T-1 is blocked by T-2");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn query_values_are_percent_encoded() {
        assert_eq!(encode_query("a b&c/d"), "a%20b%26c%2Fd");
        assert_eq!(encode_query("T-000001"), "T-000001");
    }

    #[test]
    fn every_mutation_maps_to_its_endpoint() {
        let server = MockServer::start(200, "{}");
        let api = Api::new(&server.base);

        api.create_task("p", "Title", "Goal", &["ac one".into()], "T-1")
            .unwrap();
        let request = server.next_request();
        assert!(
            request.starts_with("POST /api/tasks?project=p HTTP/1.1"),
            "{request}"
        );
        assert!(request.contains(r#""ac":["ac one"]"#), "{request}");

        api.steer("p", "T-1", "focus on AC2").unwrap();
        let request = server.next_request();
        assert!(
            request.starts_with("POST /api/tasks/T-1/steer?project=p HTTP/1.1"),
            "{request}"
        );
        assert!(request.contains(r#""prompt":"focus on AC2""#), "{request}");

        api.restart("p", "T-1", Some("again")).unwrap();
        let request = server.next_request();
        assert!(
            request.starts_with("POST /api/tasks/T-1/restart?project=p HTTP/1.1"),
            "{request}"
        );

        api.stop("p", "T-1").unwrap();
        assert!(
            server
                .next_request()
                .starts_with("POST /api/tasks/T-1/stop?project=p HTTP/1.1")
        );

        api.sync("p", "T-1").unwrap();
        assert!(
            server
                .next_request()
                .starts_with("POST /api/tasks/T-1/sync?project=p HTTP/1.1")
        );

        api.archive("p", "T-1").unwrap();
        assert!(
            server
                .next_request()
                .starts_with("POST /api/tasks/T-1/archive?project=p HTTP/1.1")
        );

        api.delete_task("p", "T-1").unwrap();
        assert!(
            server
                .next_request()
                .starts_with("DELETE /api/tasks/T-1?project=p HTTP/1.1")
        );

        api.edit_task("p", "T-1", "New title", "New goal", &[], "")
            .unwrap();
        let request = server.next_request();
        assert!(
            request.starts_with("POST /api/tasks/T-1/edit?project=p HTTP/1.1"),
            "{request}"
        );
        assert!(request.contains(r#""title":"New title""#), "{request}");
    }

    #[test]
    #[ignore = "needs the kanban server on localhost:8080"]
    fn live_server_snapshot_parses() {
        let api = Api::new("http://localhost:8080");
        let projects = api.projects().unwrap();
        assert!(
            !projects.projects.is_empty(),
            "server has no registered projects"
        );
        let project = &projects.projects[0].id;
        let board = api.board(project).unwrap();
        assert_eq!(board.id, *project);

        let raw = ureq::get(&format!(
            "http://localhost:8080/api/projects/{project}/board"
        ))
        .call()
        .unwrap()
        .into_string()
        .unwrap();
        let raw: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let raw_count = raw["board"]["tasks"].as_array().unwrap().len();
        assert_eq!(board.board.tasks.len(), raw_count);

        let sessions = api.sessions().unwrap();
        assert!(
            !sessions.projects.is_empty(),
            "sessions.json has no projects"
        );
    }
}
