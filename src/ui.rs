use crate::app::{
    AddForm, AppView, ConfirmForm, EditForm, Modal, ModelSelectForm, POLL_INTERVAL, Page,
    PendingAction, ProjectForm, RerunForm, SearchForm, SettingsForm, SpecsForm, TaskModal,
    ToastKind,
};
use crate::model::{Agent, Board, COLUMNS, Task, short_agent};
use gpui_kit::base::FocusTrapElement as _;
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _,
    badge::Badge,
    button::{Button, ButtonVariants as _},
    empty::{Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyTitle},
    h_flex,
    input::{Input, Textarea},
    spinner::Spinner,
    status_bar::StatusBar,
    theme::ThemeRegistry,
    v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::collections::HashSet;

impl Render for AppView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let modal = self.render_modal(cx);
        let toasts = self.render_toasts(cx);
        let (show_sidebar, main) = match self.page {
            Page::Projects => (
                self.sidebar_open,
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .child(self.projects_page(cx))
                    .into_any_element(),
            ),
            Page::Board => (
                true,
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .child(self.agents_bar(cx))
                    .child(self.board_view(cx))
                    .into_any_element(),
            ),
        };
        v_flex()
            .relative()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(self.header(cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .overflow_hidden()
                    .when(show_sidebar, |this| this.child(self.sidebar(cx)))
                    .child(main),
            )
            .child(self.status_bar(cx))
            .children(modal)
            .child(toasts)
    }
}

// ---- header / sidebar / agents -----------------------------------------

impl AppView {
    fn header(&mut self, cx: &mut Context<Self>) -> Div {
        let project_name = self
            .selected_project()
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "no project".to_string());
        let dark = cx.theme().mode.is_dark();
        let on_board = self.page == Page::Board;
        let notifications = self.notification_count();
        let context_label = if on_board {
            project_name
        } else {
            "Projects".to_string()
        };
        h_flex()
            .w_full()
            .flex_wrap()
            .px_4()
            .py_2()
            .gap_2()
            .border_b_1()
            .border_color(cx.theme().border)
            .when(on_board, |this| {
                this.child(
                    Button::new("back-projects")
                        .label("Projects")
                        .ghost()
                        .small()
                        .tooltip("Back to projects")
                        .on_click(cx.listener(|this, _, _, cx| this.show_projects_page(cx))),
                )
            })
            .child(
                v_flex()
                    .min_w_0()
                    .gap_0p5()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::BOLD)
                            .child("Kanban Monitor"),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .max_w_full()
                            .overflow_hidden()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .truncate()
                            .child(context_label),
                    ),
            )
            .child(div().flex_1())
            .child(h_flex().gap_1().items_center().child(live_dot(cx)))
            .when(!on_board, |this| {
                this.child(
                    icon_button("add-project-header", IconName::Plus, "Add project")
                        .primary()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_project_form(false, window, cx)
                        })),
                )
                .child(Badge::new().count(notifications).child(
                    icon_button("notifications", IconName::Bell, "Notifications").on_click(
                        cx.listener(|this, _, window, cx| {
                            let focus_handle = cx.focus_handle();
                            window.focus(&focus_handle, cx);
                            this.modal = Modal::Notifications { focus_handle };
                            cx.notify();
                        }),
                    ),
                ))
                .child(
                    icon_button(
                        "toggle-sessions",
                        if self.sidebar_open {
                            IconName::PanelLeftClose
                        } else {
                            IconName::PanelLeftOpen
                        },
                        if self.sidebar_open {
                            "Hide sessions sidebar"
                        } else {
                            "Show sessions sidebar"
                        },
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx))),
                )
            })
            .when(on_board, |this| {
                this.child(
                    icon_button("search", IconName::Search, "Search")
                        .on_click(cx.listener(|this, _, window, cx| this.open_search(window, cx))),
                )
                .child(
                    icon_button("add", IconName::Plus, "Add task")
                        .primary()
                        .on_click(cx.listener(|this, _, window, cx| this.open_add(window, cx))),
                )
                .child(
                    icon_button("refresh", IconName::RefreshCw, "Refresh").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.refresh(cx);
                            cx.notify();
                        },
                    )),
                )
                .child(
                    icon_button("specs", IconName::FileText, "Specs")
                        .on_click(cx.listener(|this, _, window, cx| this.open_specs(window, cx))),
                )
                .child({
                    let label = if self.selected_model.is_empty() {
                        "Select model".to_string()
                    } else {
                        let m = &self.selected_model;
                        if m.chars().count() > 28 {
                            let mut s: String = m.chars().take(25).collect();
                            s.push_str("...");
                            s
                        } else {
                            m.clone()
                        }
                    };
                    Button::new("model-selector")
                        .label(label)
                        .ghost()
                        .small()
                        .tooltip("Select model")
                        .on_click(
                            cx.listener(|this, _, window, cx| this.open_model_selector(window, cx)),
                        )
                })
                .child(
                    icon_button("settings", IconName::Settings, "Settings").on_click(
                        cx.listener(|this, _, window, cx| this.open_settings(window, cx)),
                    ),
                )
                .child({
                    let theme_name = cx.theme().theme_name().to_string();
                    let icon = if dark { IconName::Sun } else { IconName::Moon };
                    icon_button(
                        "theme",
                        icon,
                        format!("Theme: {theme_name} (click to cycle)"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.cycle_theme(cx)))
                })
            })
    }

    fn notification_count(&self) -> usize {
        let questions: usize = self
            .board
            .as_ref()
            .map(|board| {
                board
                    .tasks
                    .iter()
                    .filter(|task| !task.archived)
                    .map(|task| task.open_questions())
                    .sum()
            })
            .unwrap_or(0);
        questions + usize::from(self.error.is_some())
    }

    fn status_bar(&mut self, _cx: &mut Context<Self>) -> impl IntoElement {
        let left = format!("Server: {}", self.config.server_url);
        let center = if self.fetching {
            "Refreshing...".to_string()
        } else if let Some(err) = &self.error {
            format!("Error: {err}")
        } else {
            "Ready".to_string()
        };
        let sweep = match &self.sweep {
            Some(sweep) => match sweep.next_in {
                Some(next) => format!("sweep in {next}s"),
                None => "sweep idle".to_string(),
            },
            None => "sweep ?".to_string(),
        };
        let count = match self.page {
            Page::Projects => format!("{} projects", self.projects.len()),
            Page::Board => {
                let n = self
                    .board
                    .as_ref()
                    .map(|b| b.tasks.iter().filter(|t| !t.archived).count())
                    .unwrap_or(0);
                format!("{n} tasks")
            }
        };
        let right = format!("{sweep} · {count}");
        StatusBar::new().left(left).child(center).right(right)
    }

    fn sidebar(&mut self, cx: &mut Context<Self>) -> Div {
        let mut projects = Vec::new();
        let selected = self.selected.clone();
        for project in self.projects.clone() {
            let id = project.id.clone();
            let is_selected = selected.as_deref() == Some(id.as_str());
            projects.push(
                div()
                    .id(format!("project:{id}"))
                    .w_full()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .when(is_selected, |this| this.bg(cx.theme().accent))
                    .hover(|this| this.bg(cx.theme().secondary))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.select_project(id.clone(), cx);
                    }))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .truncate()
                            .child(project.name.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .truncate()
                            .child(project.id.clone()),
                    )
                    .into_any_element(),
            );
        }

        let mut sessions = Vec::new();
        for project in &self.sessions {
            sessions.push(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .pt_2()
                    .child(project.name.clone())
                    .into_any_element(),
            );
            for session in project.sessions.iter().take(8) {
                sessions.push(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .line_clamp(1)
                        .child(format!("· {}", session.title))
                        .into_any_element(),
                );
            }
        }

        v_flex()
            .w(px(260.))
            .min_w(px(260.))
            .flex_none()
            .h_full()
            .min_h_0()
            .overflow_hidden()
            .p_2()
            .gap_1()
            .border_r_1()
            .border_color(cx.theme().border)
            .child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(cx.theme().muted_foreground)
                            .child("PROJECTS"),
                    )
                    .child(div().flex_1())
                    .child(
                        icon_button("add-project", IconName::Plus, "Add project").on_click(
                            cx.listener(|this, _, window, cx| {
                                this.open_project_form(false, window, cx)
                            }),
                        ),
                    )
                    .child(
                        icon_button("edit-project", IconName::Settings2, "Edit project").on_click(
                            cx.listener(|this, _, window, cx| {
                                this.open_project_form(true, window, cx)
                            }),
                        ),
                    ),
            )
            .child(
                v_flex()
                    .id("projects")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .children(projects)
                    .children(sessions),
            )
    }

    fn agents_bar(&mut self, cx: &mut Context<Self>) -> Div {
        let agents = self
            .board
            .as_ref()
            .map(|b| b.agents.clone())
            .unwrap_or_default();
        let mut cards = Vec::new();
        for agent in &agents {
            cards.push(agent_card(agent, cx));
        }
        if cards.is_empty() {
            cards.push(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child("No agent data.")
                    .into_any_element(),
            );
        }
        v_flex()
            .w_full()
            .px_3()
            .pt_2()
            .pb_1()
            .gap_1()
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(cx.theme().muted_foreground)
                            .child("AGENTS"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(format!("updates every {}s", POLL_INTERVAL.as_secs())),
                    ),
            )
            .child(h_flex().gap_2().flex_wrap().children(cards))
    }

    // ---- projects ------------------------------------------------------

    fn projects_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if self.projects.is_empty() {
            if self.loading {
                return v_flex()
                    .flex_1()
                    .p_4()
                    .gap_2()
                    .items_center()
                    .justify_center()
                    .child(Spinner::new().small())
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child("Loading projects..."),
                    )
                    .into_any_element();
            }
            if let Some(error) = self.error.clone() {
                return v_flex()
                    .flex_1()
                    .p_4()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().danger)
                            .child(format!("Could not load projects: {error}")),
                    )
                    .child(
                        icon_button("retry-projects", IconName::RefreshCw, "Retry").on_click(
                            cx.listener(|this, _, _, cx| {
                                this.refresh(cx);
                                cx.notify();
                            }),
                        ),
                    )
                    .into_any_element();
            }
            return Empty::new()
                .header(
                    EmptyHeader::new()
                        .title(EmptyTitle::new().child("No projects registered"))
                        .description(EmptyDescription::new().child("Add one to start monitoring.")),
                )
                .content(
                    EmptyContent::new().child(
                        Button::new("empty-add-project-page")
                            .label("Add project")
                            .small()
                            .primary()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_project_form(false, window, cx)
                            })),
                    ),
                )
                .into_any_element();
        }

        let total_projects = self.projects.len();
        let mut total_active = 0usize;
        let mut total_done = 0usize;
        for p in &self.projects {
            if let Some(s) = self.project_summaries.get(&p.id) {
                total_active += s.counts.iter().take(5).sum::<usize>();
                total_done += s.counts[5];
            }
        }
        let busy = self
            .board
            .as_ref()
            .map(|b| b.agents.iter().filter(|a| a.task.is_some()).count())
            .unwrap_or(0);

        let header = v_flex()
            .gap_2()
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .w(px(24.))
                            .h(px(24.))
                            .rounded_md()
                            .bg(cx.theme().primary)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(cx.theme().primary_foreground)
                            .child("K"),
                    )
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .child("Projects"),
                    )
                    .child(div().flex_1())
                    .child(
                        Button::new("add-project-top")
                            .label("Add project")
                            .small()
                            .primary()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_project_form(false, window, cx)
                            })),
                    ),
            )
            .child(h_flex().gap_2().children(vec![
                stat_pill(format!("Projects {total_projects}"), cx),
                stat_pill(format!("Active {total_active}"), cx),
                stat_pill(format!("Done {total_done}"), cx),
                stat_pill(format!("Agents busy {busy}"), cx),
            ]));

        let mut cards = Vec::new();
        for project in self.projects.clone() {
            let id = project.id.clone();
            let summary = self.project_summaries.get(&id).cloned().unwrap_or_default();
            cards.push(project_row(&project, &summary, cx));
        }

        let stale_error = self.error.clone();
        v_flex()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .p_3()
            .gap_3()
            .child(header)
            .when_some(stale_error, |this, error| {
                this.child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().danger)
                        .child(format!("Refresh failed (showing last data): {error}")),
                )
            })
            .child(
                v_flex()
                    .id("projects-page")
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .gap_2()
                    .overflow_y_scroll()
                    .children(cards),
            )
            .into_any_element()
    }

    // ---- board ---------------------------------------------------------

    fn board_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if self.board.is_none() {
            if let Some(error) = &self.error {
                return v_flex()
                    .flex_1()
                    .p_4()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().danger)
                            .child(format!("Could not load board data: {error}")),
                    )
                    .child(icon_button("retry", IconName::RefreshCw, "Retry").on_click(
                        cx.listener(|this, _, _, cx| {
                            this.refresh(cx);
                            cx.notify();
                        }),
                    ))
                    .into_any_element();
            }
        }
        if self.projects.is_empty() {
            return Empty::new()
                .header(
                    EmptyHeader::new()
                        .title(EmptyTitle::new().child("No projects registered"))
                        .description(EmptyDescription::new().child("Add one to start monitoring.")),
                )
                .content(
                    EmptyContent::new().child(
                        Button::new("empty-add-project")
                            .label("Add project")
                            .small()
                            .primary()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_project_form(false, window, cx)
                            })),
                    ),
                )
                .into_any_element();
        }
        let Some(board) = self.board.clone() else {
            let status = if self.loading {
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(Spinner::new().small())
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child("Loading board..."),
                    )
                    .into_any_element()
            } else {
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child("No board data.")
                    .into_any_element()
            };
            return v_flex().flex_1().p_4().child(status).into_any_element();
        };
        let columns: Vec<String> = if board.columns.is_empty() {
            crate::model::COLUMNS
                .iter()
                .map(|c| c.to_string())
                .collect()
        } else {
            board.columns.clone()
        };
        let mut column_elements = Vec::new();
        for column in columns {
            let tasks: Vec<Task> = board
                .tasks
                .iter()
                .filter(|t| !t.archived && t.state == column)
                .cloned()
                .collect();
            column_elements.push(self.column(&column, tasks, &board, cx));
        }
        let stale_error = self.error.clone();
        v_flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .when_some(stale_error, |this, error| {
                this.child(
                    div()
                        .px_3()
                        .py_1()
                        .text_xs()
                        .text_color(cx.theme().danger)
                        .child(format!("Refresh failed (showing last board): {error}")),
                )
            })
            .child(
                h_flex()
                    .id("board")
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .w_full()
                    .p_2()
                    .gap_2()
                    .items_start()
                    .flex_wrap()
                    .overflow_y_scroll()
                    .children(column_elements),
            )
            .into_any_element()
    }

    fn column(
        &mut self,
        state: &str,
        tasks: Vec<Task>,
        board: &Board,
        cx: &mut Context<Self>,
    ) -> Div {
        let accent = state_color(state, cx);
        let mut cards = Vec::new();
        for task in tasks {
            let processing = board
                .agents
                .iter()
                .any(|a| a.task.as_deref() == Some(task.id.as_str()));
            cards.push(self.card(&task, processing, board.max_auto_rounds, cx));
        }
        v_flex()
            .flex_1()
            .min_w(px(260.))
            .max_w(px(420.))
            .min_h(px(320.))
            .h(px(620.))
            .overflow_hidden()
            .rounded_md()
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .child(div().h(px(3.)).w_full().rounded_t_md().bg(accent))
            .child(
                h_flex()
                    .px_2()
                    .py_1p5()
                    .gap_2()
                    .items_center()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(accent)
                            .child(state.to_string()),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(accent)
                            .child(cards.len().to_string()),
                    ),
            )
            .child(
                v_flex()
                    .id(format!("column:{state}"))
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_1()
                    .gap_1()
                    .when(cards.is_empty(), |this| {
                        this.child(
                            Empty::new()
                                .header(
                                    EmptyHeader::new().title(EmptyTitle::new().child("No tasks")),
                                )
                                .p_2()
                                .gap_1()
                                .border_0()
                                .min_h(px(0.)),
                        )
                    })
                    .children(cards),
            )
    }

    fn card(
        &mut self,
        task: &Task,
        processing: bool,
        max_rounds: u32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = task.id.clone();
        let mut actions: Vec<AnyElement> = Vec::new();

        actions.push(
            icon_button(format!("preview:{id}"), IconName::Eye, "Preview")
                .on_click(cx.listener({
                    let task = task.clone();
                    move |this, _, window, cx| this.open_task(task.clone(), window, cx)
                }))
                .into_any_element(),
        );

        if let Some(agent) = task.next_agent() {
            let id = id.clone();
            actions.push(
                icon_button(
                    format!("run:{id}"),
                    IconName::Play,
                    format!("Queue {}", short_agent(agent)),
                )
                .primary()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.run_action(
                        PendingAction::Trigger {
                            task: id.clone(),
                            agent: agent.to_string(),
                        },
                        cx,
                    );
                }))
                .into_any_element(),
            );
        }
        if task.trigger.is_some() {
            let id = id.clone();
            actions.push(
                icon_button(format!("cancel:{id}"), IconName::Close, "Cancel")
                    .warning()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.run_action(PendingAction::Cancel { task: id.clone() }, cx);
                    }))
                    .into_any_element(),
            );
        }
        if task.state == "Done" {
            let rerun_task = task.clone();
            actions.push(
                icon_button(format!("rerun:{id}"), IconName::Redo, "Re-run")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_rerun(rerun_task.clone(), window, cx)
                    }))
                    .into_any_element(),
            );
            let sync_id = id.clone();
            actions.push(
                icon_button(
                    format!("sync:{sync_id}"),
                    IconName::Check,
                    "Sync specs and archive",
                )
                .success()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.confirm(
                        PendingAction::Sync {
                            task: sync_id.clone(),
                        },
                        window,
                        cx,
                    );
                }))
                .into_any_element(),
            );
            let archive_id = id.clone();
            actions.push(
                icon_button(
                    format!("archive:{archive_id}"),
                    IconName::FolderClosed,
                    "Archive",
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.confirm(
                        PendingAction::Archive {
                            task: archive_id.clone(),
                        },
                        window,
                        cx,
                    );
                }))
                .into_any_element(),
            );
        } else {
            let id = id.clone();
            actions.push(
                icon_button(format!("delete:{id}"), IconName::Delete, "Delete")
                    .danger()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.confirm(PendingAction::Delete { task: id.clone() }, window, cx);
                    }))
                    .into_any_element(),
            );
        }

        let ac_total = task.ac.len();
        let ac_done = task.ac_done();
        let open_questions = task.open_questions();
        let run_status = run_status_label(processing, task.trigger.as_deref());
        let run_color = run_status_color(run_status, cx);

        let state_accent = state_color(&task.state, cx);
        v_flex()
            .id(format!("card:{}", task.id))
            .w_full()
            .min_w_0()
            .p_2()
            .gap_1()
            .rounded_md()
            .border_1()
            .border_color(if processing {
                cx.theme().primary
            } else if task.pending {
                cx.theme().warning
            } else {
                state_accent
            })
            .bg(cx.theme().background)
            .child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .min_w_0()
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(task.id.clone()),
                    )
                    .when_some(task.task_type.clone(), |this, task_type| {
                        let color = type_color(&task_type, cx);
                        this.child(
                            div()
                                .text_xs()
                                .px_1()
                                .rounded_sm()
                                .border_1()
                                .border_color(color)
                                .text_color(color)
                                .child(task_type),
                        )
                    })
                    .child(
                        div()
                            .text_xs()
                            .px_1()
                            .rounded_sm()
                            .border_1()
                            .border_color(run_color)
                            .text_color(run_color)
                            .child(run_status),
                    )
                    .child(div().flex_1())
                    .when(processing, |this| {
                        this.child(Spinner::new().small().color(cx.theme().primary))
                    })
                    .when(open_questions > 0, |this| {
                        this.child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().warning)
                                .child(format!("{open_questions}?")),
                        )
                    }),
            )
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .line_clamp(2)
                    .child(task.title.clone()),
            )
            .when_some(task.goal.clone(), |this, goal| {
                this.child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .line_clamp(2)
                        .child(goal),
                )
            })
            .when_some(task.model.clone(), |this, model| {
                this.child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .truncate()
                        .child(model),
                )
            })
            .when(!task.blocked_by.is_empty(), |this| {
                this.child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().danger)
                        .truncate()
                        .child(format!("Blocked by: {}", task.blocked_by.join(", "))),
                )
            })
            .when(ac_total > 0, |this| {
                let key = format!("{}:ac", task.id);
                let expanded = self.expanded_cards.contains(&key);
                let label = format!("Acceptance criteria ({ac_done}/{ac_total})");
                let mut section = v_flex().gap_0p5().child(
                    collapsible_header(label, expanded)
                        .id(format!("card-h:{key}"))
                        .on_click(cx.listener({
                            let key = key.clone();
                            move |this, _, _, cx| {
                                toggle_key(&mut this.expanded_cards, key.clone());
                                cx.notify();
                            }
                        })),
                );
                if expanded {
                    for item in &task.ac {
                        section = section.child(
                            div()
                                .text_xs()
                                .text_color(if item.done {
                                    cx.theme().muted_foreground
                                } else {
                                    cx.theme().foreground
                                })
                                .child(format!(
                                    "{} {}",
                                    if item.done { "✓" } else { "○" },
                                    item.text
                                )),
                        );
                    }
                }
                this.child(section)
            })
            .when_some(task.last.clone(), |this, last| {
                let rounds = if max_rounds > 0 {
                    format!("{}/{}", task.auto_rounds, max_rounds)
                } else {
                    task.auto_rounds.to_string()
                };
                this.child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(format!("Last: {last} · {rounds}")),
                )
            })
            .when_some(task.plan.clone(), |this, plan| {
                let key = format!("{}:plan", task.id);
                let expanded = self.expanded_cards.contains(&key);
                let mut section = v_flex().gap_0p5().child(
                    collapsible_header("Plan".to_string(), expanded)
                        .id(format!("card-h:{key}"))
                        .on_click(cx.listener({
                            let key = key.clone();
                            move |this, _, _, cx| {
                                toggle_key(&mut this.expanded_cards, key.clone());
                                cx.notify();
                            }
                        })),
                );
                if expanded {
                    section = section.child(multiline(&plan, cx.theme().muted_foreground));
                }
                this.child(section)
            })
            .when_some(task.verdict.clone(), |this, verdict| {
                let key = format!("{}:verdict", task.id);
                let expanded = self.expanded_cards.contains(&key);
                let mut section = v_flex().gap_0p5().child(
                    collapsible_header("Challenger verdict".to_string(), expanded)
                        .id(format!("card-h:{key}"))
                        .text_color(cx.theme().warning)
                        .on_click(cx.listener({
                            let key = key.clone();
                            move |this, _, _, cx| {
                                toggle_key(&mut this.expanded_cards, key.clone());
                                cx.notify();
                            }
                        })),
                );
                if expanded {
                    section = section.child(multiline(&verdict, cx.theme().warning));
                }
                this.child(section)
            })
            .when_some(task.impl_notes.clone(), |this, notes| {
                let key = format!("{}:impl_notes", task.id);
                let expanded = self.expanded_cards.contains(&key);
                let mut section = v_flex().gap_0p5().child(
                    collapsible_header("Implementation notes".to_string(), expanded)
                        .id(format!("card-h:{key}"))
                        .on_click(cx.listener({
                            let key = key.clone();
                            move |this, _, _, cx| {
                                toggle_key(&mut this.expanded_cards, key.clone());
                                cx.notify();
                            }
                        })),
                );
                if expanded {
                    section = section.child(multiline(&notes, cx.theme().muted_foreground));
                }
                this.child(section)
            })
            .when_some(task.review.clone(), |this, review| {
                let key = format!("{}:review", task.id);
                let expanded = self.expanded_cards.contains(&key);
                let color = if review.starts_with("send-back") {
                    cx.theme().danger
                } else {
                    cx.theme().success
                };
                let mut section = v_flex().gap_0p5().child(
                    collapsible_header("Review findings".to_string(), expanded)
                        .id(format!("card-h:{key}"))
                        .text_color(color)
                        .on_click(cx.listener({
                            let key = key.clone();
                            move |this, _, _, cx| {
                                toggle_key(&mut this.expanded_cards, key.clone());
                                cx.notify();
                            }
                        })),
                );
                if expanded {
                    section = section.child(multiline(&review, color));
                }
                this.child(section)
            })
            .when_some(task.done.clone(), |this, done| {
                let key = format!("{}:done", task.id);
                let expanded = self.expanded_cards.contains(&key);
                let mut section = v_flex().gap_0p5().child(
                    collapsible_header("Done".to_string(), expanded)
                        .id(format!("card-h:{key}"))
                        .on_click(cx.listener({
                            let key = key.clone();
                            move |this, _, _, cx| {
                                toggle_key(&mut this.expanded_cards, key.clone());
                                cx.notify();
                            }
                        })),
                );
                if expanded {
                    section = section.child(multiline(&done, cx.theme().muted_foreground));
                }
                this.child(section)
            })
            .when_some(task.steer.clone(), |this, steer| {
                let key = format!("{}:steer", task.id);
                let expanded = self.expanded_cards.contains(&key);
                let mut section = v_flex().gap_0p5().child(
                    collapsible_header("Steer".to_string(), expanded)
                        .id(format!("card-h:{key}"))
                        .on_click(cx.listener({
                            let key = key.clone();
                            move |this, _, _, cx| {
                                toggle_key(&mut this.expanded_cards, key.clone());
                                cx.notify();
                            }
                        })),
                );
                if expanded {
                    section = section.child(multiline(&steer, cx.theme().muted_foreground));
                }
                this.child(section)
            })
            .child(h_flex().gap_1().flex_wrap().children(actions))
            .into_any_element()
    }
}

// ---- modals ------------------------------------------------------------

impl AppView {
    fn render_modal(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let modal = std::mem::replace(&mut self.modal, Modal::None);
        let element = match &modal {
            Modal::None => None,
            Modal::Task(form) => Some(self.task_modal(form, cx)),
            Modal::Add(form) => Some(self.add_modal(form, cx)),
            Modal::Search(form) => Some(self.search_modal(form, cx)),
            Modal::Settings(form) => Some(self.settings_modal(form, cx)),
            Modal::Project(form) => Some(self.project_modal(form, cx)),
            Modal::Specs(form) => Some(self.specs_modal(form, cx)),
            Modal::Confirm(form) => Some(self.confirm_modal(form, cx)),
            Modal::Rerun(form) => Some(self.rerun_modal(form, cx)),
            Modal::Edit(form) => Some(self.edit_modal(form, cx)),
            Modal::ModelSelect(form) => Some(self.model_select_modal(form, cx)),
            Modal::Notifications { focus_handle } => {
                Some(self.notifications_modal(focus_handle, cx))
            }
        };
        self.modal = modal;
        element
    }

    fn dialog(
        &self,
        id: impl Into<gpui_kit::ElementId>,
        focus: &gpui_kit::FocusHandle,
        cx: &mut Context<Self>,
        width: f32,
        body: AnyElement,
    ) -> AnyElement {
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .occlude()
            .bg(hsla(0., 0., 0., 0.45))
            .child(
                v_flex()
                    .id("modal")
                    .track_focus(focus)
                    .focus_trap(id, focus)
                    .w(px(width))
                    .max_w_full()
                    .max_h_full()
                    .min_h_0()
                    .overflow_hidden()
                    .rounded_lg()
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().background)
                    .shadow_lg()
                    .child(body),
            )
            .into_any_element()
    }

    fn modal_header(&self, title: impl Into<SharedString>, cx: &mut Context<Self>) -> Div {
        h_flex()
            .w_full()
            .px_4()
            .py_3()
            .gap_2()
            .items_center()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                div()
                    .text_base()
                    .font_weight(FontWeight::SEMIBOLD)
                    .min_w_0()
                    .truncate()
                    .child(title.into()),
            )
            .child(div().flex_1())
            .child(
                icon_button("modal-close", IconName::Close, "Close").on_click(cx.listener(
                    |this, _, _, cx| {
                        this.modal = Modal::None;
                        cx.notify();
                    },
                )),
            )
    }

    fn task_modal(&mut self, form: &TaskModal, cx: &mut Context<Self>) -> AnyElement {
        let task = &form.task;
        let processing = self.board.as_ref().is_some_and(|b| {
            b.agents
                .iter()
                .any(|a| a.task.as_deref() == Some(task.id.as_str()))
        });
        let run_status = run_status_label(processing, task.trigger.as_deref());
        let run_color = run_status_color(run_status, cx);
        let mut body = Vec::new();
        body.push(
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(format!(
                            "{} · {}",
                            task.state,
                            task.task_type.clone().unwrap_or_default()
                        )),
                )
                .child(
                    div()
                        .text_xs()
                        .px_1()
                        .rounded_sm()
                        .border_1()
                        .border_color(run_color)
                        .text_color(run_color)
                        .child(run_status),
                )
                .into_any_element(),
        );
        body.push(field("Goal", task.goal.clone().unwrap_or_default(), cx));
        if let Some(chain) = &task.owner_chain {
            body.push(field("Owner chain", chain.clone(), cx));
        }
        if !task.blocked_by.is_empty() {
            body.push(field("Blocked by", task.blocked_by.join(", "), cx));
        }
        if !task.ac.is_empty() {
            let key = "ac";
            let expanded = form.expanded.contains(key);
            let label = format!("Acceptance criteria ({}/{})", task.ac_done(), task.ac.len());
            let key_owned = key.to_string();
            let mut ac = v_flex().gap_0p5().child(
                collapsible_header(label, expanded)
                    .id(format!("modal-h:{key}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Modal::Task(form) = &mut this.modal {
                            toggle_key(&mut form.expanded, key_owned.clone());
                            cx.notify();
                        }
                    })),
            );
            if expanded {
                for item in &task.ac {
                    ac = ac.child(
                        div()
                            .text_xs()
                            .when(item.done, |this| {
                                this.text_color(cx.theme().muted_foreground)
                            })
                            .child(format!(
                                "{} {}",
                                if item.done { "✓" } else { "○" },
                                item.text
                            )),
                    );
                }
            }
            body.push(ac.into_any_element());
        }
        if let Some(plan) = &task.plan {
            body.push(modal_text_section(
                "plan",
                "Plan",
                plan,
                form.expanded.contains("plan"),
                cx,
                cx.theme().muted_foreground,
                None,
            ));
        }
        if let Some(verdict) = &task.verdict {
            let color = cx.theme().warning;
            body.push(modal_text_section(
                "verdict",
                "Challenger verdict",
                verdict,
                form.expanded.contains("verdict"),
                cx,
                color,
                Some(color),
            ));
        }
        if let Some(notes) = &task.impl_notes {
            body.push(modal_text_section(
                "impl_notes",
                "Implementation notes",
                notes,
                form.expanded.contains("impl_notes"),
                cx,
                cx.theme().muted_foreground,
                None,
            ));
        }
        if let Some(review) = &task.review {
            let color = if review.starts_with("send-back") {
                cx.theme().danger
            } else {
                cx.theme().success
            };
            body.push(modal_text_section(
                "review",
                "Review findings",
                review,
                form.expanded.contains("review"),
                cx,
                color,
                Some(color),
            ));
        }
        if let Some(done) = &task.done {
            body.push(modal_text_section(
                "done",
                "Done",
                done,
                form.expanded.contains("done"),
                cx,
                cx.theme().muted_foreground,
                None,
            ));
        }
        if let Some(steer) = &task.steer {
            body.push(modal_text_section(
                "steer",
                "Steer",
                steer,
                form.expanded.contains("steer"),
                cx,
                cx.theme().muted_foreground,
                None,
            ));
        }

        if !form.answers.is_empty() {
            let mut questions = v_flex()
                .gap_2()
                .p_2()
                .rounded_md()
                .bg(cx.theme().secondary)
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!("Questions: {} open", form.answers.len())),
                );
            for (qid, input) in &form.answers {
                let question = task.questions.iter().find(|q| &q.id == qid);
                let mut option_buttons = Vec::new();
                if let Some(options) = question
                    .filter(|q| !q.options.is_empty())
                    .map(|q| q.options.clone())
                {
                    for option in options {
                        let input = input.clone();
                        let value = option.clone();
                        option_buttons.push(
                            Button::new(format!("option:{qid}:{option}"))
                                .label(option)
                                .xsmall()
                                .on_click(cx.listener(move |_, _, window, cx| {
                                    input.update(cx, |input, cx| {
                                        input.set_value(value.clone(), window, cx)
                                    });
                                }))
                                .into_any_element(),
                        );
                    }
                }
                questions = questions.child(
                    v_flex()
                        .gap_1()
                        .child(div().text_xs().child(format!(
                            "{qid}: {}",
                            question.map(|q| q.text.clone()).unwrap_or_default()
                        )))
                        .child(h_flex().gap_1().flex_wrap().children(option_buttons))
                        .child(div().w_full().child(Input::new(input).small())),
                );
            }
            questions = questions.child(
                Button::new("send-answers")
                    .label("Send answers")
                    .warning()
                    .on_click(cx.listener(|this, _, _, cx| this.submit_answers(cx))),
            );
            body.push(questions.into_any_element());
        }

        if task.state != "Done" {
            body.push(
                v_flex()
                    .gap_1()
                    .p_2()
                    .rounded_md()
                    .border_1()
                    .border_color(cx.theme().border)
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Steer"),
                    )
                    .child(div().w_full().child(Textarea::new(&form.steer).h(px(72.))))
                    .child(
                        Button::new("send-steer")
                            .label("Send steer")
                            .on_click(cx.listener(|this, _, _, cx| this.submit_steer(cx))),
                    )
                    .into_any_element(),
            );
        }

        if let Some(message) = &form.message {
            body.push(
                div()
                    .text_xs()
                    .text_color(cx.theme().danger)
                    .child(message.clone())
                    .into_any_element(),
            );
        }

        let mut footer = Vec::new();
        if let Some(agent) = task.next_agent() {
            let id = task.id.clone();
            footer.push(
                icon_button(
                    "modal-run",
                    IconName::Play,
                    format!("Queue to {}", short_agent(agent)),
                )
                .primary()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.run_action(
                        PendingAction::Trigger {
                            task: id.clone(),
                            agent: agent.to_string(),
                        },
                        cx,
                    );
                }))
                .into_any_element(),
            );
        }
        if task.trigger.is_some() {
            let id = task.id.clone();
            footer.push(
                icon_button("modal-cancel", IconName::Close, "Cancel")
                    .warning()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.run_action(PendingAction::Cancel { task: id.clone() }, cx);
                    }))
                    .into_any_element(),
            );
        }
        if task.state != "Done" {
            let id = task.id.clone();
            footer.push(
                icon_button("modal-stop", IconName::Square, "Stop")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.run_action(PendingAction::Stop { task: id.clone() }, cx);
                    }))
                    .into_any_element(),
            );
            if task.state == "Backlog" {
                let task = task.clone();
                footer.push(
                    icon_button("modal-edit", IconName::Settings2, "Edit")
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_edit(task.clone(), window, cx)
                        }))
                        .into_any_element(),
                );
            }
            let id = task.id.clone();
            footer.push(
                icon_button("modal-delete", IconName::Delete, "Delete")
                    .danger()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.confirm(PendingAction::Delete { task: id.clone() }, window, cx);
                    }))
                    .into_any_element(),
            );
        } else {
            let id = task.id.clone();
            let rerun_task = task.clone();
            footer.push(
                icon_button("modal-rerun", IconName::Redo, "Re-run")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_rerun(rerun_task.clone(), window, cx)
                    }))
                    .into_any_element(),
            );
            footer.push(
                icon_button("modal-sync", IconName::Check, "Sync and archive")
                    .success()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.confirm(PendingAction::Sync { task: id.clone() }, window, cx);
                    }))
                    .into_any_element(),
            );
            let id = task.id.clone();
            footer.push(
                icon_button("modal-archive", IconName::FolderClosed, "Archive")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.confirm(PendingAction::Archive { task: id.clone() }, window, cx);
                    }))
                    .into_any_element(),
            );
        }

        let content = v_flex()
            .flex_1()
            .min_h_0()
            .child(self.modal_header(format!("{} - {}", task.id, task.title), cx))
            .child(
                v_flex()
                    .id("task-modal-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_4()
                    .gap_3()
                    .children(body),
            )
            .child(
                h_flex()
                    .px_4()
                    .py_2()
                    .gap_2()
                    .flex_wrap()
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .children(footer),
            );
        self.dialog(
            "modal-task",
            &form.focus_handle,
            cx,
            900.,
            content.into_any_element(),
        )
    }

    fn add_modal(&mut self, form: &AddForm, cx: &mut Context<Self>) -> AnyElement {
        let content = v_flex()
            .min_h_0()
            .child(self.modal_header("Add task", cx))
            .child(
                v_flex()
                    .id("add-modal-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_4()
                    .gap_2()
                    .child(labeled("Title (optional)", Input::new(&form.title).small()))
                    .child(labeled("Goal", Textarea::new(&form.goal).h(px(64.))))
                    .child(labeled(
                        "Acceptance criteria (one per line)",
                        Textarea::new(&form.ac).h(px(84.)),
                    ))
                    .child(labeled(
                        "Blocked by (optional)",
                        Input::new(&form.blocked).small(),
                    ))
                    .when_some(form.error.clone(), |this, error| {
                        this.child(div().text_xs().text_color(cx.theme().danger).child(error))
                    })
                    .child(
                        h_flex().justify_end().gap_2().child(
                            Button::new("create-task")
                                .label("Create in Backlog")
                                .primary()
                                .on_click(cx.listener(|this, _, _, cx| this.submit_add(cx))),
                        ),
                    ),
            );
        self.dialog(
            "modal-add",
            &form.focus_handle,
            cx,
            560.,
            content.into_any_element(),
        )
    }

    fn search_modal(&mut self, form: &SearchForm, cx: &mut Context<Self>) -> AnyElement {
        let query = form.query.clone();
        let mut results = Vec::new();
        for hit in &form.results {
            let hit = hit.clone();
            let hit_for_click = hit.clone();
            results.push(
                div()
                    .id(format!("hit:{}", hit.id))
                    .w_full()
                    .min_w_0()
                    .p_2()
                    .rounded_md()
                    .border_1()
                    .border_color(cx.theme().border)
                    .cursor_pointer()
                    .hover(|this| this.bg(cx.theme().secondary))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let found = this.board.as_ref().and_then(|board| {
                            board
                                .tasks
                                .iter()
                                .find(|t| t.id == hit_for_click.id)
                                .cloned()
                        });
                        match found {
                            Some(task) => this.open_task(task, window, cx),
                            None => this.toast(
                                format!("{} is not on this board", hit_for_click.id),
                                ToastKind::Info,
                                cx,
                            ),
                        }
                    }))
                    .child(
                        h_flex()
                            .w_full()
                            .min_w_0()
                            .gap_2()
                            .items_center()
                            .child(div().text_xs().child(hit.id.clone()))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(hit.state.clone()),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .overflow_hidden()
                                    .text_sm()
                                    .truncate()
                                    .child(hit.title.clone()),
                            ),
                    )
                    .into_any_element(),
            );
        }
        let content = v_flex()
            .min_h_0()
            .child(self.modal_header("Search tickets", cx))
            .child(
                v_flex()
                    .id("search-modal-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_4()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_2()
                            .child(div().flex_1().child(Input::new(&query).small()))
                            .child(
                                icon_button("do-search", IconName::Search, "Search").on_click(
                                    cx.listener(|this, _, _, cx| {
                                        let value = match &this.modal {
                                            Modal::Search(form) => {
                                                form.query.read(cx).value().to_string()
                                            }
                                            _ => String::new(),
                                        };
                                        this.search(&value, cx);
                                    }),
                                ),
                            ),
                    )
                    .when(form.searching, |this| {
                        this.child(div().text_xs().child("Searching..."))
                    })
                    .when_some(form.error.clone(), |this, error| {
                        this.child(div().text_xs().text_color(cx.theme().danger).child(error))
                    })
                    .when(form.results.is_empty() && !form.searching, |this| {
                        this.child(
                            Empty::new()
                                .header(
                                    EmptyHeader::new()
                                        .title(EmptyTitle::new().child("No results"))
                                        .description(
                                            EmptyDescription::new()
                                                .child("Type a query and press Enter."),
                                        ),
                                )
                                .p_4()
                                .gap_2()
                                .border_0()
                                .min_h(px(0.)),
                        )
                    })
                    .child(
                        v_flex()
                            .id("search-results")
                            .w_full()
                            .min_w_0()
                            .gap_1()
                            .children(results),
                    ),
            );
        self.dialog(
            "modal-search",
            &form.focus_handle,
            cx,
            640.,
            content.into_any_element(),
        )
    }

    fn settings_modal(&mut self, form: &SettingsForm, cx: &mut Context<Self>) -> AnyElement {
        let current_model = form
            .model
            .clone()
            .unwrap_or_else(|| self.selected_model.clone());
        let models: Vec<String> = self.models.clone();
        let content = v_flex()
            .min_h_0()
            .child(self.modal_header("Settings", cx))
            .child(
                v_flex()
                    .id("settings-body")
                    .flex_1()
                    .min_h_0()
                    .p_4()
                    .gap_3()
                    .max_h(px(680.))
                    .overflow_y_scroll()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Server"),
                            )
                            .child(Input::new(&form.server).small())
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("Base URL of the Python kanban server."),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_end()
                            .child(
                                v_flex()
                                    .flex_1()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("Ticket prefix"),
                                    )
                                    .child(Input::new(&form.prefix).small()),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("Synced retention (days)"),
                                    )
                                    .child(Input::new(&form.retention).small()),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("Attachment retention (days)"),
                                    )
                                    .child(Input::new(&form.attachment_retention).small()),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Selected model"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(current_model.clone()),
                            )
                            .child(
                                v_flex()
                                    .id("model-list")
                                    .max_h(px(180.))
                                    .overflow_y_scroll()
                                    .gap_0p5()
                                    .children(models.into_iter().map(|model| {
                                        let selected = model == current_model;
                                        let model_for_click = model.clone();
                                        div()
                                            .id(format!("model:{model}"))
                                            .px_2()
                                            .py_1()
                                            .rounded_sm()
                                            .cursor_pointer()
                                            .when(selected, |this| this.bg(cx.theme().accent))
                                            .hover(|this| this.bg(cx.theme().secondary))
                                            .text_xs()
                                            .truncate()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                if let Modal::Settings(form) = &mut this.modal {
                                                    form.model = Some(model_for_click.clone());
                                                }
                                                cx.notify();
                                            }))
                                            .child(model)
                                    })),
                            ),
                    )
                    .child({
                        let current_theme = form.theme_name.clone();
                        let themes: Vec<String> = ThemeRegistry::global(cx)
                            .sorted_themes()
                            .into_iter()
                            .map(|theme| theme.name.to_string())
                            .collect();
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Theme"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(current_theme.clone()),
                            )
                            .child(
                                v_flex()
                                    .id("theme-list")
                                    .max_h(px(180.))
                                    .overflow_y_scroll()
                                    .gap_0p5()
                                    .children(themes.into_iter().map(|theme| {
                                        let selected = theme == current_theme;
                                        let theme_for_click = theme.clone();
                                        div()
                                            .id(format!("theme:{theme}"))
                                            .px_2()
                                            .py_1()
                                            .rounded_sm()
                                            .cursor_pointer()
                                            .when(selected, |this| this.bg(cx.theme().accent))
                                            .hover(|this| this.bg(cx.theme().secondary))
                                            .text_xs()
                                            .truncate()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                if let Modal::Settings(form) = &mut this.modal {
                                                    form.theme_name = theme_for_click.clone();
                                                }
                                                this.apply_theme_by_name(&theme_for_click, cx);
                                            }))
                                            .child(theme)
                                    })),
                            )
                    })
                    .when_some(form.message.clone(), |this, message| {
                        this.child(div().text_xs().text_color(cx.theme().danger).child(message))
                    })
                    .child(
                        h_flex().justify_end().gap_2().child(
                            Button::new("save-settings")
                                .label("Save settings")
                                .primary()
                                .on_click(cx.listener(|this, _, _, cx| this.submit_settings(cx))),
                        ),
                    ),
            );
        self.dialog(
            "modal-settings",
            &form.focus_handle,
            cx,
            700.,
            content.into_any_element(),
        )
    }

    fn model_select_modal(&mut self, form: &ModelSelectForm, cx: &mut Context<Self>) -> AnyElement {
        let current = self.selected_model.clone();
        let models: Vec<String> = self.models.clone();
        let content = v_flex()
            .min_h_0()
            .child(self.modal_header("Select model", cx))
            .child(
                v_flex()
                    .id("model-select-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_4()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Current model"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(if current.is_empty() {
                                "No model selected".to_string()
                            } else {
                                current.clone()
                            }),
                    )
                    .when(models.is_empty(), |this| {
                        this.child(
                            Empty::new()
                                .header(
                                    EmptyHeader::new()
                                        .title(EmptyTitle::new().child("No models available")),
                                )
                                .p_3()
                                .gap_1()
                                .border_0()
                                .min_h(px(0.)),
                        )
                    })
                    .when(!models.is_empty(), |this| {
                        this.child(
                            v_flex()
                                .id("model-select-list")
                                .w_full()
                                .min_w_0()
                                .gap_0p5()
                                .children(models.into_iter().map(|model| {
                                    let selected = model == current;
                                    let model_for_click = model.clone();
                                    div()
                                        .id(format!("model-select:{model}"))
                                        .px_2()
                                        .py_1()
                                        .rounded_sm()
                                        .cursor_pointer()
                                        .when(selected, |this| this.bg(cx.theme().accent))
                                        .hover(|this| this.bg(cx.theme().secondary))
                                        .text_xs()
                                        .truncate()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.select_model_from_picker(
                                                model_for_click.clone(),
                                                cx,
                                            );
                                        }))
                                        .child(model)
                                })),
                        )
                    }),
            );
        self.dialog(
            "modal-model-select",
            &form.focus_handle,
            cx,
            560.,
            content.into_any_element(),
        )
    }

    fn project_modal(&mut self, form: &ProjectForm, cx: &mut Context<Self>) -> AnyElement {
        let title = if form.editing {
            "Edit project"
        } else {
            "Add project"
        };
        let content = v_flex()
            .min_h_0()
            .child(self.modal_header(title, cx))
            .child(
                v_flex()
                    .id("project-modal-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_4()
                    .gap_2()
                    .when(!form.editing, |this| {
                        this.child(labeled(
                            "Directory (absolute path)",
                            Input::new(&form.directory).small(),
                        ))
                    })
                    .child(labeled("Name", Input::new(&form.name).small()))
                    .child(labeled(
                        "Description",
                        Input::new(&form.description).small(),
                    ))
                    .when_some(form.error.clone(), |this, error| {
                        this.child(div().text_xs().text_color(cx.theme().danger).child(error))
                    })
                    .child(
                        h_flex()
                            .justify_end()
                            .gap_2()
                            .when(form.editing, |this| {
                                let id = self.selected.clone().unwrap_or_default();
                                this.child(
                                    Button::new("remove-project")
                                        .label("Remove project")
                                        .danger()
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.confirm(
                                                PendingAction::RemoveProject {
                                                    project: id.clone(),
                                                },
                                                window,
                                                cx,
                                            );
                                        })),
                                )
                            })
                            .child(
                                Button::new("save-project")
                                    .label(if form.editing { "Save" } else { "Add project" })
                                    .primary()
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.submit_project(cx)),
                                    ),
                            ),
                    ),
            );
        self.dialog(
            "modal-project",
            &form.focus_handle,
            cx,
            560.,
            content.into_any_element(),
        )
    }

    fn specs_modal(&mut self, form: &SpecsForm, cx: &mut Context<Self>) -> AnyElement {
        let body = v_flex()
            .flex_1()
            .min_h_0()
            .child(self.modal_header(form.title.clone(), cx))
            .child(
                v_flex()
                    .id("specs-body")
                    .flex_1()
                    .min_h_0()
                    .max_h(px(680.))
                    .overflow_y_scroll()
                    .p_4()
                    .text_xs()
                    .child(multiline(&form.content, cx.theme().muted_foreground)),
            );
        self.dialog(
            "modal-specs",
            &form.focus_handle,
            cx,
            820.,
            body.into_any_element(),
        )
    }

    fn confirm_modal(&mut self, form: &ConfirmForm, cx: &mut Context<Self>) -> AnyElement {
        let action = form.action.clone();
        let destructive = action.is_destructive();
        let content = v_flex()
            .min_h_0()
            .child(self.modal_header(form.title.clone(), cx))
            .child(
                v_flex()
                    .id("confirm-modal-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_4()
                    .gap_3()
                    .child(div().text_sm().child(form.message.clone()))
                    .child(
                        h_flex()
                            .justify_end()
                            .gap_2()
                            .child(Button::new("confirm-cancel").label("Cancel").on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.modal = Modal::None;
                                    cx.notify();
                                }),
                            ))
                            .child(
                                Button::new("confirm-ok")
                                    .label(form.confirm_label.clone())
                                    .when(destructive, |button| button.danger())
                                    .when(!destructive, |button| button.primary())
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.run_action(action.clone(), cx);
                                    })),
                            ),
                    ),
            );
        self.dialog(
            "modal-confirm",
            &form.focus_handle,
            cx,
            480.,
            content.into_any_element(),
        )
    }

    fn rerun_modal(&mut self, form: &RerunForm, cx: &mut Context<Self>) -> AnyElement {
        let content = v_flex()
            .min_h_0()
            .child(self.modal_header(format!("Re-run {}", form.task.id), cx))
            .child(
                v_flex()
                    .id("rerun-modal-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_4()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child("Moves the ticket back to Planned and queues the challenger. A steer prompt is required."),
                    )
                    .child(labeled("Steer prompt", Textarea::new(&form.prompt).h(px(84.))))
                    .child(
                        h_flex().justify_end().gap_2().child(
                            Button::new("rerun-submit")
                                .label("Re-run from Planned")
                                .primary()
                                .on_click(cx.listener(|this, _, _, cx| this.submit_rerun(cx))),
                        ),
                    ),
            );
        self.dialog(
            "modal-rerun",
            &form.focus_handle,
            cx,
            560.,
            content.into_any_element(),
        )
    }

    fn edit_modal(&mut self, form: &EditForm, cx: &mut Context<Self>) -> AnyElement {
        let content = v_flex()
            .min_h_0()
            .child(self.modal_header(format!("Edit {}", form.task.id), cx))
            .child(
                v_flex()
                    .id("edit-modal-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_4()
                    .gap_2()
                    .child(labeled("Title", Input::new(&form.title).small()))
                    .child(labeled("Goal", Textarea::new(&form.goal).h(px(64.))))
                    .child(labeled(
                        "Acceptance criteria (one per line)",
                        Textarea::new(&form.ac).h(px(84.)),
                    ))
                    .child(labeled("Blocked by", Input::new(&form.blocked).small()))
                    .child(
                        h_flex().justify_end().gap_2().child(
                            Button::new("edit-submit")
                                .label("Save")
                                .primary()
                                .on_click(cx.listener(|this, _, _, cx| this.submit_edit(cx))),
                        ),
                    ),
            );
        self.dialog(
            "modal-edit",
            &form.focus_handle,
            cx,
            600.,
            content.into_any_element(),
        )
    }

    fn notifications_modal(
        &mut self,
        focus: &gpui_kit::FocusHandle,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut items: Vec<AnyElement> = Vec::new();
        if let Some(error) = self.error.clone() {
            items.push(
                div()
                    .text_xs()
                    .text_color(cx.theme().danger)
                    .child(error.to_string())
                    .into_any_element(),
            );
        }
        if let Some(board) = &self.board {
            for task in board.tasks.iter().filter(|task| !task.archived) {
                for question in task.questions.iter().filter(|q| !q.answered) {
                    items.push(
                        v_flex()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(task.id.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(question.text.clone()),
                            )
                            .into_any_element(),
                    );
                }
            }
        }
        if items.is_empty() {
            items.push(
                Empty::new()
                    .header(EmptyHeader::new().title(EmptyTitle::new().child("No notifications")))
                    .into_any_element(),
            );
        }
        let content = v_flex()
            .min_h_0()
            .child(self.modal_header("Notifications", cx))
            .child(
                v_flex()
                    .id("notifications-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_4()
                    .gap_2()
                    .children(items),
            );
        self.dialog(
            "modal-notifications",
            focus,
            cx,
            520.,
            content.into_any_element(),
        )
    }

    fn render_toasts(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let toasts = self.toasts.clone();
        let mut elements = Vec::new();
        for toast in toasts {
            let id = toast.id;
            let color = match toast.kind {
                ToastKind::Info => cx.theme().info,
                ToastKind::Success => cx.theme().success,
                ToastKind::Error => cx.theme().danger,
            };
            elements.push(
                h_flex()
                    .id(format!("toast:{id}"))
                    .w(px(360.))
                    .p_2()
                    .gap_2()
                    .rounded_md()
                    .border_1()
                    .border_color(color)
                    .bg(cx.theme().background)
                    .shadow_md()
                    .child(div().text_sm().flex_1().child(toast.message))
                    .child(
                        icon_button(format!("toast-close:{id}"), IconName::Close, "Dismiss")
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.dismiss_toast(id, cx)),
                            ),
                    )
                    .into_any_element(),
            );
        }
        v_flex()
            .absolute()
            .bottom_4()
            .right_4()
            .gap_1()
            .children(elements)
            .into_any_element()
    }
}

fn project_progress_bar(counts: &[usize; 6], total: usize, cx: &mut Context<AppView>) -> Div {
    let mut bar = h_flex()
        .w_full()
        .max_w_full()
        .h(px(8.))
        .rounded_md()
        .overflow_hidden()
        .bg(cx.theme().secondary);
    if total == 0 {
        return bar;
    }
    for (index, count) in counts.iter().enumerate() {
        if *count == 0 {
            continue;
        }
        let color = state_color(COLUMNS[index], cx);
        bar = bar.child(
            div()
                .h_full()
                .min_w(px(2.))
                .flex_grow(*count as f32)
                .flex_shrink(1.)
                .flex_basis(px(0.))
                .bg(color),
        );
    }
    bar
}

fn state_color(state: &str, cx: &mut Context<AppView>) -> Hsla {
    match state {
        "Backlog" => cx.theme().muted_foreground,
        "Planned" => cx.theme().info,
        "Challenged" => cx.theme().warning,
        "In Progress" => cx.theme().primary,
        "Review" => cx.theme().accent,
        "Done" => cx.theme().success,
        _ => cx.theme().muted_foreground,
    }
}

fn stat_pill(label: String, cx: &mut Context<AppView>) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .px_2()
        .py_1()
        .rounded_full()
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().secondary.opacity(0.6))
        .text_xs()
        .text_center()
        .text_color(cx.theme().muted_foreground)
        .child(label)
}

fn project_row(
    project: &crate::model::ProjectEntry,
    summary: &crate::app::ProjectSummary,
    cx: &mut Context<AppView>,
) -> AnyElement {
    let id = project.id.clone();
    let counts = summary.counts;
    let total: usize = counts.iter().sum();
    let active: usize = counts.iter().take(5).sum();
    let done = counts[5];
    let open_id = id.clone();
    let edit_id = id.clone();
    let remove_id = id.clone();
    let subtitle = project.description.clone();
    h_flex()
        .id(format!("project-row:{id}"))
        .w_full()
        .p_3()
        .gap_3()
        .rounded_lg()
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().background)
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .min_w_0()
                        .child(
                            div()
                                .min_w_0()
                                .overflow_hidden()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .truncate()
                                .child(project.name.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .truncate()
                                .child(project.id.clone()),
                        ),
                )
                .when(!subtitle.trim().is_empty(), |this| {
                    this.child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .truncate()
                            .child(subtitle),
                    )
                })
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .truncate()
                        .child(project.directory.clone()),
                )
                .child(
                    h_flex()
                        .gap_1()
                        .flex_wrap()
                        .child(
                            div()
                                .px_2()
                                .py_0p5()
                                .rounded_full()
                                .bg(cx.theme().secondary)
                                .text_xs()
                                .child(format!("Active {active}")),
                        )
                        .child(
                            div()
                                .px_2()
                                .py_0p5()
                                .rounded_full()
                                .bg(cx.theme().success.opacity(0.2))
                                .text_color(cx.theme().success)
                                .text_xs()
                                .child(format!("Done {done}")),
                        )
                        .when(summary.loading, |this| {
                            this.child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("loading..."),
                            )
                        }),
                )
                .child(project_progress_bar(&counts, total, cx).w_full())
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(
                            COLUMNS
                                .iter()
                                .zip(counts.iter())
                                .map(|(name, count)| format!("{name} {count}"))
                                .collect::<Vec<_>>()
                                .join(" · "),
                        ),
                )
                .when_some(summary.error.clone(), |this, err| {
                    this.child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().danger)
                            .child(err.to_string()),
                    )
                }),
        )
        .child(
            v_flex()
                .flex_none()
                .gap_1()
                .child(
                    Button::new(format!("open:{id}"))
                        .label("Open")
                        .small()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.select_project(open_id.clone(), cx);
                        })),
                )
                .child(
                    icon_button(format!("edit:{id}"), IconName::Settings, "Edit project").on_click(
                        cx.listener({
                            let edit_id = edit_id.clone();
                            move |this, _, window, cx| {
                                this.selected = Some(edit_id.clone());
                                this.open_project_form(true, window, cx);
                            }
                        }),
                    ),
                )
                .child(
                    icon_button(format!("remove:{id}"), IconName::Close, "Remove project")
                        .danger()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.confirm(
                                PendingAction::RemoveProject {
                                    project: remove_id.clone(),
                                },
                                window,
                                cx,
                            );
                        })),
                ),
        )
        .into_any_element()
}

fn type_color(task_type: &str, cx: &mut Context<AppView>) -> Hsla {
    match task_type {
        "FEAT" => cx.theme().info,
        "BUG" => cx.theme().danger,
        "SPIKE" => cx.theme().warning,
        _ => cx.theme().muted_foreground,
    }
}

fn agent_color(agent_id: &str, cx: &mut Context<AppView>) -> Hsla {
    match agent_id {
        "kanban-planner" => cx.theme().info,
        "kanban-challenger" => cx.theme().warning,
        "kanban-editor" => cx.theme().primary,
        "kanban-reviewer" => cx.theme().success,
        _ => cx.theme().muted_foreground,
    }
}

// ---- small helpers -----------------------------------------------------

/// Run-status label derived from live agent/trigger state (AC: Processing > Queued > Idle).
fn run_status_label(processing: bool, trigger: Option<&str>) -> &'static str {
    if processing {
        "Processing"
    } else if trigger.is_some() {
        "Queued"
    } else {
        "Idle"
    }
}

fn run_status_color(status: &str, cx: &mut Context<AppView>) -> Hsla {
    match status {
        "Processing" => cx.theme().primary,
        "Queued" => cx.theme().warning,
        _ => cx.theme().muted_foreground,
    }
}

fn toggle_key(set: &mut HashSet<String>, key: String) {
    if !set.remove(&key) {
        set.insert(key);
    }
}

fn collapsible_header(label: String, expanded: bool) -> Div {
    let chevron = if expanded { "▾" } else { "▸" };
    div()
        .w_full()
        .cursor_pointer()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .child(format!("{chevron} {label}"))
}

fn modal_text_section(
    key: &str,
    label: impl Into<String>,
    value: &str,
    expanded: bool,
    cx: &mut Context<AppView>,
    color: Hsla,
    header_color: Option<Hsla>,
) -> AnyElement {
    let key_owned = key.to_string();
    let mut header = collapsible_header(label.into(), expanded);
    if let Some(hc) = header_color {
        header = header.text_color(hc);
    }
    let mut section =
        v_flex()
            .gap_0p5()
            .child(header.id(format!("modal-h:{key}")).on_click(cx.listener(
                move |this, _, _, cx| {
                    if let Modal::Task(form) = &mut this.modal {
                        toggle_key(&mut form.expanded, key_owned.clone());
                        cx.notify();
                    }
                },
            )));
    if expanded {
        section = section.child(multiline(value, color));
    }
    section.into_any_element()
}

/// Icon-only button at the standard button size. The tooltip and the
/// accessibility label carry the meaning the glyph cannot.
fn icon_button(
    id: impl Into<SharedString>,
    icon: IconName,
    label: impl Into<SharedString>,
) -> Button {
    let label = label.into();
    Button::new(id.into())
        .icon(icon)
        .tooltip(label.clone())
        .accessibility_label(label)
}

fn labeled(label: impl Into<SharedString>, control: impl IntoElement) -> Div {
    v_flex()
        .gap_1()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .child(label.into()),
        )
        .child(div().w_full().child(control))
}

fn field(label: &'static str, value: String, cx: &mut Context<AppView>) -> AnyElement {
    let color = cx.theme().muted_foreground;
    v_flex()
        .gap_0p5()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .child(label),
        )
        .child(multiline(&value, color))
        .into_any_element()
}

/// GPUI 0.3 has no pre-wrap: render each line as its own element so plans,
/// notes and specs keep their structure.
fn multiline(text: &str, color: Hsla) -> Div {
    let mut block = v_flex().w_full().min_w_0().gap_0p5();
    for line in text.lines() {
        block = if line.is_empty() {
            block.child(div().h(px(6.)))
        } else {
            block.child(
                div()
                    .w_full()
                    .min_w_0()
                    .overflow_hidden()
                    .text_xs()
                    .text_color(color)
                    .child(line.to_string()),
            )
        };
    }
    block
}

fn live_dot(cx: &App) -> Div {
    h_flex()
        .gap_1()
        .items_center()
        .child(div().size_2().rounded_full().bg(cx.theme().success))
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child("live"),
        )
}

fn agent_card(agent: &Agent, cx: &mut Context<AppView>) -> AnyElement {
    let working = agent.task.is_some();
    let accent = agent_color(&agent.id, cx);
    let status_color = if working {
        accent
    } else {
        cx.theme().muted_foreground
    };
    v_flex()
        .w(px(220.))
        .p_2()
        .gap_0p5()
        .rounded_md()
        .border_1()
        .border_color(accent)
        .child(
            h_flex()
                .gap_1()
                .items_center()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(accent)
                        .child(agent.name.clone()),
                )
                .child(div().flex_1())
                .when(working, |this| {
                    this.child(Spinner::new().small().color(cx.theme().primary))
                })
                .child(
                    div()
                        .text_xs()
                        .text_color(status_color)
                        .child(match &agent.task {
                            Some(task) => task.clone(),
                            None => "idle".to_string(),
                        }),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .line_clamp(1)
                .child(if agent.last_action.is_empty() {
                    agent.task.clone().unwrap_or_default()
                } else {
                    agent.last_action.clone()
                }),
        )
        .into_any_element()
}
