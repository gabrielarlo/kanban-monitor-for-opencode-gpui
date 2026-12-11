use crate::api::{Api, Result as ApiResult};
use crate::config::{self, Config};
use crate::model::{
    Agent, Board, BoardResponse, BoardSettings, ModelList, ProjectEntry, ProjectsFile, SearchHit,
    SessionProject, SessionsFile, SweepStatus, Task,
};
use gpui_kit::component::{
    Theme,
    input::{InputState, TextareaState},
    theme::{ThemeConfig, ThemeRegistry},
};
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::collections::{BTreeMap, HashSet};
use std::time::Duration;

pub const POLL_INTERVAL: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Page {
    Projects,
    Board,
}

#[derive(Clone, Debug)]
pub struct ProjectSummary {
    pub loading: bool,
    pub error: Option<SharedString>,
    pub counts: [usize; 6],
}

impl Default for ProjectSummary {
    fn default() -> Self {
        Self {
            loading: true,
            error: None,
            counts: [0; 6],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub id: u64,
    pub kind: ToastKind,
    pub message: String,
}

/// A mutation the UI can send to the server, kept as data so confirmation
/// dialogs can hold it without storing closures.
#[derive(Clone, Debug)]
pub enum PendingAction {
    Trigger { task: String, agent: String },
    Cancel { task: String },
    Stop { task: String },
    Delete { task: String },
    Archive { task: String },
    Sync { task: String },
    Restart { task: String, prompt: String },
    RemoveProject { project: String },
}

impl PendingAction {
    pub fn is_destructive(&self) -> bool {
        matches!(
            self,
            PendingAction::Delete { .. }
                | PendingAction::Archive { .. }
                | PendingAction::Sync { .. }
                | PendingAction::RemoveProject { .. }
        )
    }
}

pub struct ConfirmForm {
    pub title: SharedString,
    pub message: SharedString,
    pub confirm_label: SharedString,
    pub action: PendingAction,
    pub focus_handle: gpui_kit::FocusHandle,
}

pub struct RerunForm {
    pub task: Task,
    pub prompt: gpui_kit::Entity<TextareaState>,
    pub focus_handle: gpui_kit::FocusHandle,
}

pub struct EditForm {
    pub task: Task,
    pub title: gpui_kit::Entity<InputState>,
    pub goal: gpui_kit::Entity<TextareaState>,
    pub ac: gpui_kit::Entity<TextareaState>,
    pub blocked: gpui_kit::Entity<InputState>,
    pub focus_handle: gpui_kit::FocusHandle,
}

pub struct AddForm {
    pub title: gpui_kit::Entity<InputState>,
    pub goal: gpui_kit::Entity<TextareaState>,
    pub ac: gpui_kit::Entity<TextareaState>,
    pub blocked: gpui_kit::Entity<InputState>,
    pub error: Option<SharedString>,
    pub focus_handle: gpui_kit::FocusHandle,
}

pub struct SearchForm {
    pub query: gpui_kit::Entity<InputState>,
    pub results: Vec<SearchHit>,
    pub searching: bool,
    pub error: Option<SharedString>,
    pub focus_handle: gpui_kit::FocusHandle,
}

pub struct SettingsForm {
    pub server: gpui_kit::Entity<InputState>,
    pub prefix: gpui_kit::Entity<InputState>,
    pub retention: gpui_kit::Entity<InputState>,
    pub attachment_retention: gpui_kit::Entity<InputState>,
    pub model: Option<String>,
    pub theme_name: String,
    pub message: Option<SharedString>,
    pub focus_handle: gpui_kit::FocusHandle,
}

pub struct ProjectForm {
    pub editing: bool,
    pub directory: gpui_kit::Entity<InputState>,
    pub name: gpui_kit::Entity<InputState>,
    pub description: gpui_kit::Entity<InputState>,
    pub error: Option<SharedString>,
    pub focus_handle: gpui_kit::FocusHandle,
}

pub struct TaskModal {
    pub task: Task,
    /// One input per open question, keyed by question id.
    pub answers: Vec<(String, gpui_kit::Entity<InputState>)>,
    pub steer: gpui_kit::Entity<TextareaState>,
    pub message: Option<SharedString>,
    /// Collapsible sections expanded in this preview (default collapsed).
    pub expanded: HashSet<String>,
    pub focus_handle: gpui_kit::FocusHandle,
}

pub struct SpecsForm {
    pub title: SharedString,
    pub content: SharedString,
    pub focus_handle: gpui_kit::FocusHandle,
}

pub struct ModelSelectForm {
    pub focus_handle: gpui_kit::FocusHandle,
}

pub enum Modal {
    None,
    Task(TaskModal),
    Add(AddForm),
    Search(SearchForm),
    Settings(SettingsForm),
    Project(ProjectForm),
    Specs(SpecsForm),
    Confirm(ConfirmForm),
    Rerun(RerunForm),
    Edit(EditForm),
    ModelSelect(ModelSelectForm),
    Notifications { focus_handle: gpui_kit::FocusHandle },
}

struct Fetched {
    projects: ApiResult<ProjectsFile>,
    sessions: ApiResult<SessionsFile>,
    sweep: ApiResult<SweepStatus>,
    models: ApiResult<ModelList>,
    board: Option<ApiResult<BoardResponse>>,
    settings: Option<ApiResult<BoardSettings>>,
    project_boards: BTreeMap<String, ApiResult<BoardResponse>>,
}

pub struct AppView {
    pub api: Api,
    pub config: Config,
    pub projects: Vec<ProjectEntry>,
    pub sessions: Vec<SessionProject>,
    pub selected: Option<String>,
    pub board: Option<Board>,
    pub sweep: Option<SweepStatus>,
    pub models: Vec<String>,
    pub selected_model: String,
    pub settings: Option<BoardSettings>,
    pub page: Page,
    pub project_summaries: BTreeMap<String, ProjectSummary>,
    pub loading: bool,
    pub fetching: bool,
    pub error: Option<SharedString>,
    pub modal: Modal,
    pub toasts: Vec<Toast>,
    next_toast: u64,
    /// Expanded collapsible card sections, keyed as "{task_id}:{section}".
    pub expanded_cards: HashSet<String>,
    /// Whether the projects/sessions sidebar is open on the Projects page.
    pub sidebar_open: bool,
}

impl AppView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let config = config::load();
        let api = Api::new(&config.server_url);
        let mut this = Self {
            api,
            config,
            projects: Vec::new(),
            sessions: Vec::new(),
            selected: None,
            board: None,
            sweep: None,
            models: Vec::new(),
            selected_model: String::new(),
            settings: None,
            page: Page::Projects,
            project_summaries: BTreeMap::new(),
            loading: true,
            fetching: false,
            error: None,
            modal: Modal::None,
            toasts: Vec::new(),
            next_toast: 0,
            expanded_cards: HashSet::new(),
            sidebar_open: false,
        };
        let _ = window;
        let initial_theme = this.config.theme.clone();
        this.apply_theme_by_name(&initial_theme, cx);
        this.start_poll(cx);
        this.refresh(cx);
        this
    }

    fn start_poll(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                if this
                    .update(cx, |this, cx| {
                        this.refresh(cx);
                    })
                    .is_err()
                {
                    break;
                }
                cx.background_executor().timer(POLL_INTERVAL).await;
            }
        })
        .detach();
    }

    pub fn selected_project(&self) -> Option<&ProjectEntry> {
        let id = self.selected.as_deref()?;
        self.projects.iter().find(|p| p.id == id)
    }

    pub fn select_project(&mut self, id: String, cx: &mut Context<Self>) {
        if self.selected.as_deref() == Some(id.as_str()) && self.page == Page::Board {
            return;
        }
        self.selected = Some(id);
        self.page = Page::Board;
        self.board = None;
        self.loading = true;
        self.refresh(cx);
        cx.notify();
    }

    pub fn show_projects_page(&mut self, cx: &mut Context<Self>) {
        self.page = Page::Projects;
        self.refresh(cx);
        cx.notify();
    }

    pub fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_open = !self.sidebar_open;
        cx.notify();
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.fetching {
            return;
        }
        self.fetching = true;
        let api = self.api.clone();
        let selected = self.selected.clone();
        let on_projects = self.page == Page::Projects;
        let project_ids: Vec<String> = if on_projects {
            self.projects.iter().map(|p| p.id.clone()).collect()
        } else {
            Vec::new()
        };
        cx.spawn(async move |this, cx| {
            let fetched = cx
                .background_executor()
                .spawn(async move { fetch_snapshot(api, selected, on_projects, project_ids) })
                .await;
            this.update(cx, |this, cx| {
                this.apply(fetched);
                this.fetching = false;
                this.loading = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn apply(&mut self, fetched: Fetched) {
        match fetched.projects {
            Ok(projects) => {
                self.projects = projects.projects;
                let valid = self
                    .selected
                    .as_ref()
                    .is_some_and(|id| self.projects.iter().any(|p| &p.id == id));
                if !valid {
                    self.selected = self.projects.first().map(|p| p.id.clone());
                    self.board = None;
                }
            }
            Err(error) => self.error = Some(format!("projects: {error}").into()),
        }
        if let Ok(sessions) = fetched.sessions {
            self.sessions = sessions.projects;
        }
        if let Ok(sweep) = fetched.sweep {
            self.sweep = Some(sweep);
        }
        if let Ok(models) = fetched.models {
            self.models = models.defaults;
            if self.selected_model.is_empty() {
                self.selected_model = models.selected;
            }
        }
        if let Some(board) = fetched.board {
            match board {
                Ok(response) => {
                    self.board = Some(response.board);
                    self.error = None;
                }
                Err(error) => self.error = Some(format!("board: {error}").into()),
            }
        }
        if let Some(settings) = fetched.settings {
            if let Ok(settings) = settings {
                self.selected_model = settings.selected_model.clone();
                self.settings = Some(settings);
            }
        }
        for (id, result) in fetched.project_boards {
            match result {
                Ok(response) => {
                    self.project_summaries.insert(
                        id,
                        ProjectSummary {
                            loading: false,
                            error: None,
                            counts: response.board.state_counts(),
                        },
                    );
                }
                Err(error) => {
                    self.project_summaries.insert(
                        id,
                        ProjectSummary {
                            loading: false,
                            error: Some(format!("{error}").into()),
                            counts: [0; 6],
                        },
                    );
                }
            }
        }
        for project in &self.projects {
            self.project_summaries
                .entry(project.id.clone())
                .or_insert_with(ProjectSummary::default);
        }
    }

    // ---- toasts ---------------------------------------------------------

    pub fn toast(&mut self, message: impl Into<String>, kind: ToastKind, cx: &mut Context<Self>) {
        let id = self.next_toast;
        self.next_toast += 1;
        self.toasts.push(Toast {
            id,
            kind,
            message: message.into(),
        });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(6)).await;
            this.update(cx, |this, cx| {
                this.toasts.retain(|t| t.id != id);
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    pub fn dismiss_toast(&mut self, id: u64, cx: &mut Context<Self>) {
        self.toasts.retain(|t| t.id != id);
        cx.notify();
    }

    pub fn current_theme_name(cx: &App) -> String {
        Theme::global(cx).theme_name().to_string()
    }

    pub fn resolve_theme_name(name: &str, cx: &App) -> String {
        let registry = ThemeRegistry::global(cx);
        let name = name.trim();
        if name.eq_ignore_ascii_case("light") {
            return registry.default_light_theme().name.to_string();
        }
        if name.eq_ignore_ascii_case("dark") {
            return registry.default_dark_theme().name.to_string();
        }
        if let Some(theme) = registry.themes().get(name) {
            return theme.name.to_string();
        }
        if let Some(theme) = registry
            .themes()
            .values()
            .find(|theme| theme.name.eq_ignore_ascii_case(name))
        {
            return theme.name.to_string();
        }
        registry.default_light_theme().name.to_string()
    }

    /// Apply a named theme immediately and persist the resolved theme name.
    pub fn apply_theme_by_name(&mut self, requested: &str, cx: &mut Context<Self>) {
        let resolved = Self::resolve_theme_name(requested, cx);
        let registry = ThemeRegistry::global(cx);
        let theme_config: std::rc::Rc<ThemeConfig> = registry
            .themes()
            .get(resolved.as_str())
            .cloned()
            .unwrap_or_else(|| registry.default_light_theme().clone());

        if theme_config.mode.is_dark() {
            Theme::global_mut(cx).dark_theme = theme_config.clone();
        } else {
            Theme::global_mut(cx).light_theme = theme_config.clone();
        }
        Theme::change(theme_config.mode, None, cx);

        self.config.theme = resolved;
        if let Err(error) = config::save(&self.config) {
            self.toast(
                format!("Could not save theme: {error}"),
                ToastKind::Error,
                cx,
            );
        }
        cx.notify();
    }

    /// Cycle to the next registered theme (header control).
    pub fn cycle_theme(&mut self, cx: &mut Context<Self>) {
        let registry = ThemeRegistry::global(cx);
        let mut names: Vec<String> = registry
            .sorted_themes()
            .into_iter()
            .map(|theme| theme.name.to_string())
            .collect();
        if names.is_empty() {
            let light = registry.default_light_theme().name.to_string();
            let dark = registry.default_dark_theme().name.to_string();
            names.push(light.clone());
            if dark != light {
                names.push(dark);
            }
        }
        let current = Self::current_theme_name(cx);
        let idx = names.iter().position(|name| name == &current).unwrap_or(0);
        let next = names[(idx + 1) % names.len()].clone();
        self.apply_theme_by_name(&next, cx);
    }

    // ---- mutations ------------------------------------------------------

    pub fn confirm(&mut self, action: PendingAction, window: &mut Window, cx: &mut Context<Self>) {
        let (title, message, confirm_label) = match &action {
            PendingAction::Delete { task } => (
                "Delete ticket",
                format!("Delete {task}? This cannot be undone."),
                "Delete ticket",
            ),
            PendingAction::Archive { task } => (
                "Archive ticket",
                format!("Archive {task}? It will be hidden from the board."),
                "Archive ticket",
            ),
            PendingAction::Sync { task } => (
                "Sync specs & archive",
                format!("Sync {task} into specs.md and archive it?"),
                "Sync & archive",
            ),
            PendingAction::RemoveProject { project } => (
                "Remove project",
                format!("Remove {project} from the registry? The directory is not touched."),
                "Remove project",
            ),
            _ => ("Confirm", "Run this action?".to_string(), "Confirm"),
        };
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        self.modal = Modal::Confirm(ConfirmForm {
            title: title.into(),
            message: message.into(),
            confirm_label: confirm_label.into(),
            action,
            focus_handle,
        });
        cx.notify();
    }

    pub fn run_action(&mut self, action: PendingAction, cx: &mut Context<Self>) {
        let api = self.api.clone();
        let project = self.selected.clone().unwrap_or_default();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { dispatch(api, project, action) })
                .await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(message) => this.toast(message, ToastKind::Success, cx),
                    Err(error) => this.toast(error.to_string(), ToastKind::Error, cx),
                }
                this.modal = Modal::None;
                this.refresh(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    // ---- modal openers --------------------------------------------------

    pub fn open_task(&mut self, task: Task, window: &mut Window, cx: &mut Context<Self>) {
        let answers: Vec<(String, gpui_kit::Entity<InputState>)> = task
            .questions
            .iter()
            .filter(|q| !q.answered)
            .map(|q| {
                let placeholder = if q.options.is_empty() {
                    "Type answer...".to_string()
                } else {
                    format!("Or type your own ({})", q.options.join(" / "))
                };
                let id = q.id.clone();
                let input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
                (id, input)
            })
            .collect();
        let steer = cx.new(|cx| TextareaState::new(window, cx).placeholder("Steer prompt..."));
        let focus_handle = cx.focus_handle();
        let focus_target = answers
            .first()
            .map(|(_, input)| input.read(cx).focus_handle(cx))
            .unwrap_or_else(|| focus_handle.clone());
        window.focus(&focus_target, cx);
        self.modal = Modal::Task(TaskModal {
            task,
            answers,
            steer,
            message: None,
            expanded: HashSet::new(),
            focus_handle,
        });
        cx.notify();
    }

    pub fn open_add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = cx.new(|cx| InputState::new(window, cx).placeholder("Title (optional)"));
        let goal = cx.new(|cx| TextareaState::new(window, cx).placeholder("Goal (one sentence)"));
        let ac = cx.new(|cx| {
            TextareaState::new(window, cx).placeholder("Acceptance criteria (one per line)")
        });
        let blocked = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Blocked by (comma separated ids, optional)")
        });
        let focus_handle = cx.focus_handle();
        let focus_target = title.read(cx).focus_handle(cx);
        window.focus(&focus_target, cx);
        self.modal = Modal::Add(AddForm {
            title,
            goal,
            ac,
            blocked,
            error: None,
            focus_handle,
        });
        cx.notify();
    }

    pub fn open_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let query = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Search by id, title, goal, notes...")
        });
        cx.subscribe(&query, |this, input, event, cx| {
            if matches!(
                event,
                gpui_kit::component::input::InputEvent::PressEnter { .. }
            ) {
                let value = input.read(cx).value().to_string();
                this.search(&value, cx);
            }
        })
        .detach();
        let focus_handle = cx.focus_handle();
        let focus_target = query.read(cx).focus_handle(cx);
        window.focus(&focus_target, cx);
        self.modal = Modal::Search(SearchForm {
            query,
            results: Vec::new(),
            searching: false,
            error: None,
            focus_handle,
        });
        cx.notify();
    }

    pub fn search(&mut self, query: &str, cx: &mut Context<Self>) {
        let Some(project) = self.selected.clone() else {
            return;
        };
        let api = self.api.clone();
        let query = query.to_string();
        if let Modal::Search(form) = &mut self.modal {
            form.searching = true;
            form.error = None;
        }
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { api.search(&project, &query) })
                .await;
            this.update(cx, |this, cx| {
                if let Modal::Search(form) = &mut this.modal {
                    form.searching = false;
                    match result {
                        Ok(response) => form.results = response.results,
                        Err(error) => form.error = Some(error.to_string().into()),
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let settings = self.settings.clone().unwrap_or_default();
        let prefix = settings.ticket_prefix.clone();
        let retention = settings.synced_retention_days.to_string();
        let attachment = settings.attachment_retention_days.to_string();
        let server =
            cx.new(|cx| InputState::new(window, cx).default_value(self.config.server_url.clone()));
        let prefix_input = cx.new(|cx| InputState::new(window, cx).default_value(prefix));
        let retention_input = cx.new(|cx| InputState::new(window, cx).default_value(retention));
        let attachment_input = cx.new(|cx| InputState::new(window, cx).default_value(attachment));
        let focus_handle = cx.focus_handle();
        let focus_target = server.read(cx).focus_handle(cx);
        window.focus(&focus_target, cx);
        self.modal = Modal::Settings(SettingsForm {
            server,
            prefix: prefix_input,
            retention: retention_input,
            attachment_retention: attachment_input,
            model: self.settings.as_ref().map(|s| s.selected_model.clone()),
            theme_name: Self::current_theme_name(cx),
            message: None,
            focus_handle,
        });
        cx.notify();
    }

    pub fn open_model_selector(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        self.modal = Modal::ModelSelect(ModelSelectForm {
            focus_handle: focus_handle.clone(),
        });
        cx.notify();
    }

    pub fn select_model_from_picker(&mut self, model: String, cx: &mut Context<Self>) {
        self.selected_model = model.clone();
        self.modal = Modal::None;
        let api = self.api.clone();
        let project = self.selected.clone().unwrap_or_default();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { api.select_model(&project, &model) })
                .await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(_) => this.toast("Model selected", ToastKind::Success, cx),
                    Err(error) => this.toast(
                        format!("Model select failed: {error}"),
                        ToastKind::Error,
                        cx,
                    ),
                }
                this.refresh(cx);
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    pub fn open_project_form(
        &mut self,
        editing: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (directory, name, description) = if editing {
            match self.selected_project() {
                Some(project) => (
                    project.directory.clone(),
                    project.name.clone(),
                    project.description.clone(),
                ),
                None => (String::new(), String::new(), String::new()),
            }
        } else {
            (String::new(), String::new(), String::new())
        };
        let directory_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(directory)
                .placeholder("Absolute directory path")
        });
        let name_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(name)
                .placeholder("Project name")
        });
        let description_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(description)
                .placeholder("Description (optional)")
        });
        let focus_handle = cx.focus_handle();
        let focus_target = directory_input.read(cx).focus_handle(cx);
        window.focus(&focus_target, cx);
        self.modal = Modal::Project(ProjectForm {
            editing,
            directory: directory_input,
            name: name_input,
            description: description_input,
            error: None,
            focus_handle,
        });
        cx.notify();
    }

    pub fn open_rerun(&mut self, task: Task, window: &mut Window, cx: &mut Context<Self>) {
        let prompt = cx.new(|cx| {
            TextareaState::new(window, cx).placeholder("What should the next agent focus on?")
        });
        let focus_handle = cx.focus_handle();
        let focus_target = prompt.read(cx).focus_handle(cx);
        window.focus(&focus_target, cx);
        self.modal = Modal::Rerun(RerunForm {
            task,
            prompt,
            focus_handle,
        });
        cx.notify();
    }

    pub fn open_edit(&mut self, task: Task, window: &mut Window, cx: &mut Context<Self>) {
        let ac = task
            .ac
            .iter()
            .map(|a| a.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        let blocked = task.blocked_by.join(", ");
        let title = cx.new(|cx| InputState::new(window, cx).default_value(task.title.clone()));
        let goal = cx.new(|cx| {
            TextareaState::new(window, cx).default_value(task.goal.clone().unwrap_or_default())
        });
        let ac_input = cx.new(|cx| TextareaState::new(window, cx).default_value(ac));
        let blocked_input = cx.new(|cx| InputState::new(window, cx).default_value(blocked));
        let focus_handle = cx.focus_handle();
        let focus_target = title.read(cx).focus_handle(cx);
        window.focus(&focus_target, cx);
        self.modal = Modal::Edit(EditForm {
            title,
            goal,
            ac: ac_input,
            blocked: blocked_input,
            task,
            focus_handle,
        });
        cx.notify();
    }

    pub fn open_specs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(project) = self.selected.clone() else {
            return;
        };
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        self.modal = Modal::Specs(SpecsForm {
            title: "Specs".into(),
            content: "Loading...".into(),
            focus_handle,
        });
        cx.notify();

        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { api.specs(&project) })
                .await;
            this.update(cx, |this, cx| match result {
                Ok(specs) => {
                    if let Modal::Specs(form) = &mut this.modal {
                        form.title = format!("{} · {}", specs.project, specs.path).into();
                        form.content = if specs.exists {
                            specs.content.into()
                        } else {
                            "No specs.md yet.".into()
                        };
                        cx.notify();
                    }
                }
                Err(error) => {
                    this.modal = Modal::None;
                    this.toast(error.to_string(), ToastKind::Error, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    // ---- form submissions ----------------------------------------------

    pub fn submit_add(&mut self, cx: &mut Context<Self>) {
        let Modal::Add(form) = &self.modal else {
            return;
        };
        let title = form.title.read(cx).value().to_string();
        let goal = form.goal.read(cx).value().to_string();
        let ac = lines(&form.ac.read(cx).value());
        let blocked = form.blocked.read(cx).value().to_string();
        if title.trim().is_empty() && goal.trim().is_empty() {
            if let Modal::Add(form) = &mut self.modal {
                form.error = Some("Title or goal is required".into());
            }
            cx.notify();
            return;
        }
        let project = self.selected.clone().unwrap_or_default();
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { api.create_task(&project, &title, &goal, &ac, &blocked) })
                .await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(_) => {
                        this.modal = Modal::None;
                        this.toast("Task created in Backlog", ToastKind::Success, cx);
                        this.refresh(cx);
                    }
                    Err(error) => {
                        if let Modal::Add(form) = &mut this.modal {
                            form.error = Some(error.to_string().into());
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn submit_edit(&mut self, cx: &mut Context<Self>) {
        let Modal::Edit(form) = &self.modal else {
            return;
        };
        let id = form.task.id.clone();
        let title = form.title.read(cx).value().to_string();
        let goal = form.goal.read(cx).value().to_string();
        let ac = lines(&form.ac.read(cx).value());
        let blocked = form.blocked.read(cx).value().to_string();
        let project = self.selected.clone().unwrap_or_default();
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { api.edit_task(&project, &id, &title, &goal, &ac, &blocked) })
                .await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(_) => {
                        this.modal = Modal::None;
                        this.toast("Task updated", ToastKind::Success, cx);
                        this.refresh(cx);
                    }
                    Err(error) => this.toast(error.to_string(), ToastKind::Error, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn submit_rerun(&mut self, cx: &mut Context<Self>) {
        let Modal::Rerun(form) = &self.modal else {
            return;
        };
        let id = form.task.id.clone();
        let prompt = form.prompt.read(cx).value().to_string();
        if prompt.trim().is_empty() {
            return;
        }
        self.modal = Modal::None;
        self.run_action(PendingAction::Restart { task: id, prompt }, cx);
    }

    pub fn submit_answers(&mut self, cx: &mut Context<Self>) {
        let Modal::Task(form) = &self.modal else {
            return;
        };
        let id = form.task.id.clone();
        let mut answers = BTreeMap::new();
        for (qid, input) in &form.answers {
            let value = input.read(cx).value().trim().to_string();
            if !value.is_empty() {
                answers.insert(qid.clone(), value);
            }
        }
        if answers.is_empty() {
            if let Modal::Task(form) = &mut self.modal {
                form.message = Some("Type at least one answer".into());
            }
            cx.notify();
            return;
        }
        let project = self.selected.clone().unwrap_or_default();
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { api.answers(&project, &id, &answers) })
                .await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(_) => {
                        this.modal = Modal::None;
                        this.toast("Answers sent, planner re-queued", ToastKind::Success, cx);
                        this.refresh(cx);
                    }
                    Err(error) => {
                        if let Modal::Task(form) = &mut this.modal {
                            form.message = Some(error.to_string().into());
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn submit_steer(&mut self, cx: &mut Context<Self>) {
        let Modal::Task(form) = &self.modal else {
            return;
        };
        let id = form.task.id.clone();
        let prompt = form.steer.read(cx).value().to_string();
        if prompt.trim().is_empty() {
            return;
        }
        let project = self.selected.clone().unwrap_or_default();
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { api.steer(&project, &id, &prompt) })
                .await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(_) => {
                        this.modal = Modal::None;
                        this.toast("Steer saved, next agent queued", ToastKind::Success, cx);
                        this.refresh(cx);
                    }
                    Err(error) => {
                        if let Modal::Task(form) = &mut this.modal {
                            form.message = Some(error.to_string().into());
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn submit_settings(&mut self, cx: &mut Context<Self>) {
        let Modal::Settings(form) = &self.modal else {
            return;
        };
        let server = form.server.read(cx).value().trim().to_string();
        let prefix = form.prefix.read(cx).value().trim().to_string();
        let retention = form.retention.read(cx).value().trim().parse::<i64>().ok();
        let attachment = form
            .attachment_retention
            .read(cx)
            .value()
            .trim()
            .parse::<i64>()
            .ok();
        let model = form.model.clone();
        let theme_name = form.theme_name.clone();
        let project = self.selected.clone().unwrap_or_default();

        let url_changed = server != self.config.server_url && !server.is_empty();
        if url_changed {
            self.config.server_url = server;
            let _ = config::save(&self.config);
            self.api = Api::new(&self.config.server_url);
        }
        if theme_name != Self::current_theme_name(cx) {
            self.apply_theme_by_name(&theme_name, cx);
        }
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let mut patch = serde_json::Map::new();
            if !prefix.is_empty() {
                patch.insert("ticketPrefix".into(), prefix.into());
            }
            if let Some(retention) = retention {
                patch.insert("syncedRetentionDays".into(), retention.into());
            }
            if let Some(attachment) = attachment {
                patch.insert("attachmentRetentionDays".into(), attachment.into());
            }
            if let Some(model) = model {
                patch.insert("selectedModel".into(), model.clone().into());
                let model_api = api.clone();
                let model_project = project.clone();
                let _ = cx
                    .background_executor()
                    .spawn(async move { model_api.select_model(&model_project, &model) })
                    .await;
            }
            let result = cx
                .background_executor()
                .spawn(async move { api.save_settings(&project, serde_json::Value::Object(patch)) })
                .await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(_) => {
                        this.modal = Modal::None;
                        this.toast("Settings saved", ToastKind::Success, cx);
                        this.refresh(cx);
                    }
                    Err(error) => {
                        if let Modal::Settings(form) = &mut this.modal {
                            form.message = Some(error.to_string().into());
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn submit_project(&mut self, cx: &mut Context<Self>) {
        let Modal::Project(form) = &self.modal else {
            return;
        };
        let editing = form.editing;
        let directory = form.directory.read(cx).value().to_string();
        let name = form.name.read(cx).value().to_string();
        let description = form.description.read(cx).value().to_string();
        let api = self.api.clone();
        let selected = self.selected.clone().unwrap_or_default();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    if editing {
                        api.edit_project(&selected, &name, &description)
                    } else {
                        api.add_project(&directory, &name, &description)
                    }
                })
                .await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(_) => {
                        this.modal = Modal::None;
                        this.toast(
                            if editing {
                                "Project updated"
                            } else {
                                "Project added"
                            },
                            ToastKind::Success,
                            cx,
                        );
                        this.refresh(cx);
                    }
                    Err(error) => {
                        if let Modal::Project(form) = &mut this.modal {
                            form.error = Some(error.to_string().into());
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

fn fetch_snapshot(
    api: Api,
    selected: Option<String>,
    on_projects: bool,
    project_ids: Vec<String>,
) -> Fetched {
    let projects = api.projects();
    let sessions = api.sessions();
    let sweep = api.sweep_status();
    let models = api.models();
    let selected = selected.or_else(|| {
        projects
            .as_ref()
            .ok()
            .and_then(|p| p.projects.first().map(|p| p.id.clone()))
    });
    let board = selected.as_deref().map(|project| api.board(project));
    let settings = selected.as_deref().map(|project| api.settings(project));
    let mut project_boards = BTreeMap::new();
    if on_projects {
        let ids = if project_ids.is_empty() {
            projects
                .as_ref()
                .ok()
                .map(|p| p.projects.iter().map(|p| p.id.clone()).collect())
                .unwrap_or_default()
        } else {
            project_ids
        };
        for id in ids {
            project_boards.insert(id.clone(), api.board(&id));
        }
    }
    Fetched {
        projects,
        sessions,
        sweep,
        models,
        board,
        settings,
        project_boards,
    }
}

fn dispatch(api: Api, project: String, action: PendingAction) -> ApiResult<String> {
    let project = project.as_str();
    match action {
        PendingAction::Trigger { task, agent } => {
            api.trigger(project, &task, &agent)?;
            Ok(format!(
                "Queued {task} to {}",
                crate::model::short_agent(&agent)
            ))
        }
        PendingAction::Cancel { task } => {
            api.cancel_trigger(project, &task)?;
            Ok(format!("Cancelled {task}"))
        }
        PendingAction::Stop { task } => {
            api.stop(project, &task)?;
            Ok(format!("Stopped {task}"))
        }
        PendingAction::Delete { task } => {
            api.delete_task(project, &task)?;
            Ok(format!("Deleted {task}"))
        }
        PendingAction::Archive { task } => {
            api.archive(project, &task)?;
            Ok(format!("Archived {task}"))
        }
        PendingAction::Sync { task } => {
            api.sync(project, &task)?;
            Ok(format!("Synced {task} to specs.md"))
        }
        PendingAction::Restart { task, prompt } => {
            api.restart(project, &task, Some(&prompt))?;
            Ok(format!("Re-queued {task}"))
        }
        PendingAction::RemoveProject { project } => {
            api.remove_project(&project)?;
            Ok(format!("Removed {project}"))
        }
    }
}

/// Split a textarea into one non-empty trimmed line per entry.
pub fn lines(text: &str) -> Vec<String> {
    text.lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

pub fn agent_for_task<'a>(agents: &'a [Agent], task: &Task) -> Option<&'a Agent> {
    agents
        .iter()
        .find(|a| a.task.as_deref() == Some(task.id.as_str()))
}
