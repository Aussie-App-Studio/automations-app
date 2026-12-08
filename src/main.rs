#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod tasks;

use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, RichText, Stroke, Vec2};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};
use tasks::{AutomationTask, NewTaskRequest, ScheduleKind};

const BG_CANVAS: Color32 = Color32::from_rgb(15, 17, 23);
const BG_PANEL: Color32 = Color32::from_rgb(20, 23, 32);
const BG_CARD: Color32 = Color32::from_rgb(25, 29, 41);
const BG_CARD_HOVER: Color32 = Color32::from_rgb(31, 36, 51);
const BORDER_SUBTLE: Color32 = Color32::from_rgb(42, 48, 66);
const ACCENT_CYAN: Color32 = Color32::from_rgb(56, 189, 248);
const ACCENT_BLUE: Color32 = Color32::from_rgb(37, 99, 235);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(241, 245, 249);
const TEXT_SECONDARY: Color32 = Color32::from_rgb(148, 163, 184);
const TEXT_MUTED: Color32 = Color32::from_rgb(100, 116, 139);
const GREEN_FG: Color32 = Color32::from_rgb(52, 211, 153);
const GREEN_BG: Color32 = Color32::from_rgb(6, 78, 59);
const CYAN_BG: Color32 = Color32::from_rgb(12, 74, 110);
const RED_FG: Color32 = Color32::from_rgb(248, 113, 113);
const RED_BG: Color32 = Color32::from_rgb(127, 29, 29);

enum BgMsg {
    TasksLoaded(Result<Vec<AutomationTask>, String>),
    ActionDone {
        message: String,
        is_error: bool,
        needs_admin: bool,
        refresh: bool,
    },
    ElevatedChecked(bool),
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum FilterMode {
    Personal,
    Suggested,
    All,
}

struct Toast {
    message: String,
    is_error: bool,
    needs_admin: bool,
    created: Instant,
}

struct NewTaskModal {
    open: bool,
    name: String,
    command: String,
    schedule_kind: ScheduleKind,
    hour: u8,
    minute: u8,
    headless: bool,
    description: String,
    error: Option<String>,
}

impl Default for NewTaskModal {
    fn default() -> Self {
        Self {
            open: false,
            name: String::new(),
            command: String::new(),
            schedule_kind: ScheduleKind::Daily,
            hour: 9,
            minute: 0,
            headless: true,
            description: String::new(),
            error: None,
        }
    }
}

struct AutomationsApp {
    tasks: Vec<AutomationTask>,
    loading: bool,
    busy_task: Option<String>,
    filter_mode: FilterMode,
    search: String,
    selected_name: Option<String>,
    confirm_delete: Option<String>,
    is_admin: bool,
    toast: Option<Toast>,
    new_modal: NewTaskModal,
    tx: Sender<BgMsg>,
    rx: Receiver<BgMsg>,
}

impl AutomationsApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_theme(&cc.egui_ctx);
        let (tx, rx) = mpsc::channel();

        let app = Self {
            tasks: Vec::new(),
            loading: true,
            busy_task: None,
            filter_mode: FilterMode::Personal,
            search: String::new(),
            selected_name: None,
            confirm_delete: None,
            is_admin: false,
            toast: None,
            new_modal: NewTaskModal::default(),
            tx,
            rx,
        };

        app.spawn_refresh(&cc.egui_ctx);
        app.spawn_admin_check(&cc.egui_ctx);
        app
    }

    fn spawn_admin_check(&self, ctx: &egui::Context) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let elevated = tasks::is_elevated();
            let _ = tx.send(BgMsg::ElevatedChecked(elevated));
            ctx.request_repaint();
        });
    }

    fn spawn_refresh(&self, ctx: &egui::Context) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let res = tasks::fetch_tasks();
            let _ = tx.send(BgMsg::TasksLoaded(res));
            ctx.request_repaint();
        });
    }

    fn spawn_action<F>(&mut self, ctx: &egui::Context, task_name: Option<String>, ok_msg: String, f: F)
    where
        F: FnOnce() -> Result<(), String> + Send + 'static,
    {
        self.busy_task = task_name;
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            match f() {
                Ok(()) => {
                    let _ = tx.send(BgMsg::ActionDone {
                        message: ok_msg,
                        is_error: false,
                        needs_admin: false,
                        refresh: true,
                    });
                }
                Err(e) => {
                    let needs_admin = e.to_lowercase().contains("administrator")
                        || e.to_lowercase().contains("access denied");
                    let _ = tx.send(BgMsg::ActionDone {
                        message: e,
                        is_error: true,
                        needs_admin,
                        refresh: false,
                    });
                }
            }
            ctx.request_repaint();
        });
    }

    fn poll_bg(&mut self, ctx: &egui::Context) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                BgMsg::TasksLoaded(res) => {
                    self.loading = false;
                    match res {
                        Ok(list) => {
                            self.tasks = list;
                            if let Some(sel) = &self.selected_name {
                                if !self.tasks.iter().any(|t| &t.name == sel) {
                                    self.selected_name = None;
                                }
                            }
                        }
                        Err(e) => {
                            self.toast = Some(Toast {
                                message: e,
                                is_error: true,
                                needs_admin: false,
                                created: Instant::now(),
                            });
                        }
                    }
                }
                BgMsg::ActionDone {
                    message,
                    is_error,
                    needs_admin,
                    refresh,
                } => {
                    self.busy_task = None;
                    self.confirm_delete = None;
                    self.toast = Some(Toast {
                        message,
                        is_error,
                        needs_admin,
                        created: Instant::now(),
                    });
                    if refresh {
                        self.loading = true;
                        self.spawn_refresh(ctx);
                    }
                }
                BgMsg::ElevatedChecked(v) => {
                    self.is_admin = v;
                }
            }
        }

        if let Some(t) = &self.toast {
            let timeout = if t.needs_admin { 12 } else { 5 };
            if t.created.elapsed() > Duration::from_secs(timeout) {
                self.toast = None;
            }
        }
    }

    fn filtered_tasks(&self) -> Vec<AutomationTask> {
        let q = self.search.trim().to_lowercase();
        self.tasks
            .iter()
            .filter(|t| match self.filter_mode {
                FilterMode::Personal => {
                    t.is_custom && (!t.is_suggested || !t.state.eq_ignore_ascii_case("Disabled"))
                }
                FilterMode::Suggested => t.is_suggested,
                FilterMode::All => true,
            })
            .filter(|t| {
                if q.is_empty() {
                    return true;
                }
                t.display_name.to_lowercase().contains(&q)
                    || t.name.to_lowercase().contains(&q)
                    || t.description.to_lowercase().contains(&q)
                    || t.schedule.to_lowercase().contains(&q)
                    || t.execute.to_lowercase().contains(&q)
                    || t.arguments.to_lowercase().contains(&q)
            })
            .cloned()
            .collect()
    }
}

impl eframe::App for AutomationsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_bg(ctx);

        let personal_count = self
            .tasks
            .iter()
            .filter(|t| t.is_custom && (!t.is_suggested || !t.state.eq_ignore_ascii_case("Disabled")))
            .count();
        let suggested_count = self.tasks.iter().filter(|t| t.is_suggested).count();
        let running_count = self
            .tasks
            .iter()
            .filter(|t| t.is_custom && t.state.eq_ignore_ascii_case("Running"))
            .count();

        // Top Header
        egui::TopBottomPanel::top("header")
            .frame(
                egui::Frame::new()
                    .fill(BG_PANEL)
                    .inner_margin(Margin::symmetric(20, 14))
                    .stroke(Stroke::new(1.0, BORDER_SUBTLE)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Automations")
                                    .font(FontId::proportional(21.0))
                                    .strong()
                                    .color(TEXT_PRIMARY),
                            );
                            if self.is_admin {
                                badge(ui, "Admin", Color32::from_rgb(196, 181, 253), Color32::from_rgb(76, 29, 149));
                            }
                        });
                        let subtitle = if self.loading && self.tasks.is_empty() {
                            "Loading scheduled tasks...".to_string()
                        } else if running_count > 0 {
                            format!("{personal_count} personal · {running_count} running")
                        } else {
                            format!("{personal_count} personal automations")
                        };
                        ui.label(RichText::new(subtitle).size(12.5).color(TEXT_SECONDARY));
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let new_btn = egui::Button::new(
                            RichText::new("+ New Automation")
                                .color(Color32::WHITE)
                                .strong()
                                .size(13.0),
                        )
                        .fill(ACCENT_BLUE)
                        .corner_radius(CornerRadius::same(8))
                        .min_size(Vec2::new(0.0, 32.0));
                        if ui.add(new_btn).clicked() {
                            self.new_modal = NewTaskModal {
                                open: true,
                                ..Default::default()
                            };
                        }

                        ui.add_space(6.0);

                        let refresh_label = if self.loading { "Refreshing..." } else { "Refresh" };
                        let refresh_btn = egui::Button::new(
                            RichText::new(refresh_label).color(TEXT_PRIMARY).size(13.0),
                        )
                        .fill(BG_CARD)
                        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                        .corner_radius(CornerRadius::same(8))
                        .min_size(Vec2::new(0.0, 32.0));
                        if ui.add_enabled(!self.loading, refresh_btn).clicked() {
                            self.loading = true;
                            self.spawn_refresh(ctx);
                        }

                        ui.add_space(6.0);

                        let ts_btn = egui::Button::new(
                            RichText::new("Task Scheduler").color(TEXT_SECONDARY).size(12.5),
                        )
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                        .corner_radius(CornerRadius::same(8))
                        .min_size(Vec2::new(0.0, 32.0));
                        if ui
                            .add(ts_btn)
                            .on_hover_text("Open Windows Task Scheduler (taskschd.msc)")
                            .clicked()
                        {
                            tasks::open_task_scheduler();
                        }
                    });
                });
            });

        // Bottom Toast Bar (only visible when there's a toast)
        if let Some(toast) = &self.toast {
            let msg = toast.message.clone();
            let is_error = toast.is_error;
            let needs_admin = toast.needs_admin;
            let bg = if is_error {
                Color32::from_rgb(69, 10, 10)
            } else {
                Color32::from_rgb(6, 55, 42)
            };
            let fg = if is_error { RED_FG } else { GREEN_FG };

            egui::TopBottomPanel::bottom("toast_bar")
                .frame(
                    egui::Frame::new()
                        .fill(bg)
                        .inner_margin(Margin::symmetric(18, 10))
                        .stroke(Stroke::new(1.0, fg.linear_multiply(0.4))),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&msg).color(fg).size(13.0));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("Dismiss").size(12.0).color(TEXT_SECONDARY))
                                        .fill(Color32::TRANSPARENT),
                                )
                                .clicked()
                            {
                                self.toast = None;
                            }
                            if needs_admin && !self.is_admin {
                                let admin_btn = egui::Button::new(
                                    RichText::new("Relaunch as Admin")
                                        .color(Color32::WHITE)
                                        .strong()
                                        .size(12.5),
                                )
                                .fill(ACCENT_BLUE)
                                .corner_radius(CornerRadius::same(6));
                                if ui.add(admin_btn).clicked() {
                                    if tasks::relaunch_as_admin().is_ok() {
                                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                    }
                                }
                            }
                        });
                    });
                });
        }

        // Right Detail Drawer (if a task is selected)
        let selected_task = self
            .selected_name
            .as_ref()
            .and_then(|sel| self.tasks.iter().find(|t| &t.name == sel))
            .cloned();

        if let Some(task) = selected_task {
            egui::SidePanel::right("details_panel")
                .resizable(true)
                .default_width(330.0)
                .min_width(280.0)
                .max_width(460.0)
                .frame(
                    egui::Frame::new()
                        .fill(BG_PANEL)
                        .inner_margin(Margin::same(18))
                        .stroke(Stroke::new(1.0, BORDER_SUBTLE)),
                )
                .show(ctx, |ui| {
                    self.render_details_panel(ui, ctx, &task);
                });
        }

        // Main Central Panel
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG_CANVAS).inner_margin(Margin::same(18)))
            .show(ctx, |ui| {
                // Filter & Search Row
                ui.horizontal(|ui| {
                    filter_pill(
                        ui,
                        &format!("My Automations ({personal_count})"),
                        self.filter_mode == FilterMode::Personal,
                        || self.filter_mode = FilterMode::Personal,
                    );
                    ui.add_space(4.0);
                    filter_pill(
                        ui,
                        &format!("Suggested Automations ({suggested_count})"),
                        self.filter_mode == FilterMode::Suggested,
                        || self.filter_mode = FilterMode::Suggested,
                    );
                    ui.add_space(4.0);
                    filter_pill(
                        ui,
                        &format!("All Tasks ({})", self.tasks.len()),
                        self.filter_mode == FilterMode::All,
                        || self.filter_mode = FilterMode::All,
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let search_edit = egui::TextEdit::singleline(&mut self.search)
                            .hint_text("Search tasks, schedules, commands...")
                            .desired_width(240.0)
                            .margin(Margin::symmetric(10, 6));
                        ui.add(search_edit);
                    });
                });

                ui.add_space(14.0);

                if self.loading && self.tasks.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.vertical_centered(|ui| {
                            ui.spinner();
                            ui.add_space(8.0);
                            ui.label(RichText::new("Reading Windows Task Scheduler...").color(TEXT_SECONDARY));
                        });
                    });
                    return;
                }

                let visible = self.filtered_tasks();
                if visible.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            RichText::new("No matching automations found.")
                                .color(TEXT_MUTED)
                                .size(14.0),
                        );
                    });
                    return;
                }

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 10.0;
                        for task in &visible {
                            self.render_task_card(ui, ctx, task);
                        }
                        ui.add_space(8.0);
                    });
            });

        // New Automation Modal
        if self.new_modal.open {
            self.render_new_modal(ctx);
        }
    }
}

impl AutomationsApp {
    fn render_task_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, task: &AutomationTask) {
        let is_selected = self.selected_name.as_deref() == Some(&task.name);
        let is_busy = self.busy_task.as_deref() == Some(&task.name);
        let is_running = task.state.eq_ignore_ascii_case("Running");
        let is_disabled = task.state.eq_ignore_ascii_case("Disabled");

        let border_color = if is_selected { ACCENT_CYAN } else { BORDER_SUBTLE };
        let fill_color = if is_selected { BG_CARD_HOVER } else { BG_CARD };

        let frame = egui::Frame::new()
            .fill(fill_color)
            .stroke(Stroke::new(if is_selected { 1.5 } else { 1.0 }, border_color))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(16, 13));

        let resp = frame
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical(|ui| {
                    // Top row: Title + Badges on left, Action buttons on right
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&task.display_name)
                                .size(15.0)
                                .strong()
                                .color(if is_disabled { TEXT_SECONDARY } else { TEXT_PRIMARY }),
                        );
                        ui.add_space(6.0);
                        status_badge(ui, &task.state);
                        if task.user_id.eq_ignore_ascii_case("SYSTEM") {
                            badge(ui, "SYSTEM", TEXT_SECONDARY, Color32::from_rgb(30, 41, 59));
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if is_busy {
                                ui.spinner();
                                return;
                            }

                            // Enable / Disable button
                            let toggle_label = if is_disabled { "Enable" } else { "Disable" };
                            let toggle_btn = egui::Button::new(
                                RichText::new(toggle_label)
                                    .size(12.5)
                                    .color(if is_disabled { GREEN_FG } else { TEXT_SECONDARY }),
                            )
                            .fill(Color32::from_rgb(30, 35, 48))
                            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                            .corner_radius(CornerRadius::same(7))
                            .min_size(Vec2::new(66.0, 28.0));

                            if ui.add(toggle_btn).clicked() {
                                let name = task.name.clone();
                                let display = task.display_name.clone();
                                let enable = is_disabled;
                                let verb = if enable { "Enabled" } else { "Disabled" };
                                self.spawn_action(
                                    ctx,
                                    Some(name.clone()),
                                    format!("{verb} {display}"),
                                    move || tasks::set_task_enabled(&name, enable),
                                );
                            }

                            if !is_disabled || is_running {
                                ui.add_space(4.0);

                                // Run / Stop button
                                let (act_label, act_fg, act_bg) = if is_running {
                                    ("Stop", RED_FG, Color32::from_rgb(69, 15, 20))
                                } else {
                                    ("Run", Color32::WHITE, ACCENT_BLUE)
                                };
                                let act_btn = egui::Button::new(
                                    RichText::new(act_label).size(12.5).strong().color(act_fg),
                                )
                                .fill(act_bg)
                                .corner_radius(CornerRadius::same(7))
                                .min_size(Vec2::new(56.0, 28.0));

                                if ui.add(act_btn).clicked() {
                                    let name = task.name.clone();
                                    let display = task.display_name.clone();
                                    if is_running {
                                        self.spawn_action(
                                            ctx,
                                            Some(name.clone()),
                                            format!("Stopped {display}"),
                                            move || tasks::stop_task(&name),
                                        );
                                    } else {
                                        self.spawn_action(
                                            ctx,
                                            Some(name.clone()),
                                            format!("Started {display}"),
                                            move || tasks::run_task(&name),
                                        );
                                    }
                                }
                            }
                        });
                    });

                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(&task.schedule)
                            .size(13.0)
                            .color(ACCENT_CYAN.linear_multiply(0.92)),
                    );

                    if self.filter_mode == FilterMode::Suggested && !task.description.is_empty() {
                        ui.add_space(4.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(&task.description)
                                    .size(12.5)
                                    .color(TEXT_SECONDARY),
                            )
                            .wrap(),
                        );
                    }

                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!("Last: {}", task.last_run))
                                .size(12.0)
                                .color(TEXT_MUTED),
                        );
                        ui.label(RichText::new("·").size(12.0).color(TEXT_MUTED));
                        let res_color = if task.last_result == 0 || task.last_result == 267009 {
                            GREEN_FG
                        } else if task.last_result == 267011 {
                            TEXT_MUTED
                        } else {
                            RED_FG
                        };
                        ui.label(
                            RichText::new(&task.last_result_text)
                                .size(12.0)
                                .color(res_color),
                        );
                        if task.next_run != "—" {
                            ui.label(RichText::new("·").size(12.0).color(TEXT_MUTED));
                            ui.label(
                                RichText::new(format!("Next: {}", task.next_run))
                                    .size(12.0)
                                    .color(TEXT_SECONDARY),
                            );
                        }
                    });
                });
            })
            .response;

        // Click card background to toggle details drawer
        let interact = ui.interact(resp.rect, ui.id().with(&task.name), egui::Sense::click());
        if interact.clicked() {
            if is_selected {
                self.selected_name = None;
            } else {
                self.selected_name = Some(task.name.clone());
                self.confirm_delete = None;
            }
        }
    }

    fn render_details_panel(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, task: &AutomationTask) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(&task.display_name)
                    .size(17.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(
                        egui::Button::new(RichText::new("X").size(13.0).strong().color(TEXT_SECONDARY))
                            .fill(Color32::TRANSPARENT),
                    )
                    .clicked()
                {
                    self.selected_name = None;
                    self.confirm_delete = None;
                }
            });
        });

        ui.label(RichText::new(&task.name).size(11.5).monospace().color(TEXT_MUTED));
        ui.add_space(8.0);
        status_badge(ui, &task.state);

        if !task.description.trim().is_empty() {
            ui.add_space(10.0);
            ui.label(RichText::new(&task.description).size(12.5).color(TEXT_SECONDARY));
        }

        ui.add_space(14.0);
        ui.separator();
        ui.add_space(10.0);

        egui::ScrollArea::vertical().show(ui, |ui| {
            detail_row(ui, "Schedule", &task.schedule);
            detail_row(ui, "Next Run", &task.next_run);
            detail_row(ui, "Last Run", &task.last_run);
            detail_row(ui, "Last Result", &task.last_result_text);
            let run_as = if task.user_id.is_empty() {
                "Current user".to_string()
            } else if !task.run_level.is_empty() {
                format!("{} ({})", task.user_id, task.run_level)
            } else {
                task.user_id.clone()
            };
            detail_row(ui, "Run As", &run_as);

            ui.add_space(10.0);
            ui.label(RichText::new("COMMAND").size(11.0).strong().color(TEXT_MUTED));
            ui.add_space(4.0);
            let full_cmd = if task.arguments.is_empty() {
                task.execute.clone()
            } else {
                format!("{} {}", task.execute, task.arguments)
            };
            egui::Frame::new()
                .fill(BG_CANVAS)
                .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(
                        egui::Label::new(
                            RichText::new(&full_cmd)
                                .monospace()
                                .size(11.5)
                                .color(TEXT_SECONDARY),
                        )
                        .wrap()
                        .selectable(true),
                    );
                });

            if let Some(script_path) = &task.script_path {
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let open_btn = egui::Button::new(
                        RichText::new("Open Script").size(12.5).color(TEXT_PRIMARY),
                    )
                    .fill(BG_CARD)
                    .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                    .corner_radius(CornerRadius::same(7));
                    if ui.add(open_btn).clicked() {
                        tasks::open_file_default(script_path);
                    }

                    let folder_btn = egui::Button::new(
                        RichText::new("Show in Folder").size(12.5).color(TEXT_PRIMARY),
                    )
                    .fill(BG_CARD)
                    .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                    .corner_radius(CornerRadius::same(7));
                    if ui.add(folder_btn).clicked() {
                        tasks::reveal_file_in_explorer(script_path);
                    }
                });
            }

            ui.add_space(18.0);
            ui.separator();
            ui.add_space(12.0);

            // Delete with 2-step confirmation
            let confirming = self.confirm_delete.as_deref() == Some(&task.name);
            if confirming {
                ui.label(
                    RichText::new("Delete this scheduled task permanently?")
                        .size(12.5)
                        .color(RED_FG),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let yes_btn = egui::Button::new(
                        RichText::new("Confirm Delete").size(12.5).strong().color(Color32::WHITE),
                    )
                    .fill(RED_BG)
                    .corner_radius(CornerRadius::same(7));
                    if ui.add(yes_btn).clicked() {
                        let name = task.name.clone();
                        let display = task.display_name.clone();
                        self.spawn_action(
                            ctx,
                            Some(name.clone()),
                            format!("Deleted {display}"),
                            move || tasks::delete_task(&name),
                        );
                    }
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Cancel").size(12.5).color(TEXT_SECONDARY))
                                .fill(BG_CARD)
                                .corner_radius(CornerRadius::same(7)),
                        )
                        .clicked()
                    {
                        self.confirm_delete = None;
                    }
                });
            } else {
                let del_btn = egui::Button::new(
                    RichText::new("Delete Automation").size(12.5).color(RED_FG),
                )
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::new(1.0, RED_FG.linear_multiply(0.45)))
                .corner_radius(CornerRadius::same(7));
                if ui.add(del_btn).clicked() {
                    self.confirm_delete = Some(task.name.clone());
                }
            }
        });
    }

    fn render_new_modal(&mut self, ctx: &egui::Context) {
        let mut keep_open = true;
        let mut submit_req: Option<NewTaskRequest> = None;

        egui::Window::new("New Automation")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(430.0, 0.0))
            .open(&mut keep_open)
            .frame(
                egui::Frame::window(&ctx.style())
                    .fill(BG_PANEL)
                    .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::same(18)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 10.0;

                ui.label(RichText::new("Name").size(12.5).color(TEXT_SECONDARY));
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_modal.name)
                        .hint_text("e.g. Clean_Downloads_Evening")
                        .desired_width(f32::INFINITY),
                );

                ui.label(
                    RichText::new("PowerShell Command or .ps1 Script Path")
                        .size(12.5)
                        .color(TEXT_SECONDARY),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_modal.command)
                        .hint_text("e.g. C:\\Scripts\\backup.ps1  or  Stop-Process -Name ...")
                        .desired_width(f32::INFINITY),
                );

                ui.label(RichText::new("Schedule").size(12.5).color(TEXT_SECONDARY));
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.new_modal.schedule_kind, ScheduleKind::Daily, "Daily");
                    ui.selectable_value(
                        &mut self.new_modal.schedule_kind,
                        ScheduleKind::Weekdays,
                        "Mon-Fri",
                    );
                    ui.selectable_value(
                        &mut self.new_modal.schedule_kind,
                        ScheduleKind::AtLogon,
                        "At Logon",
                    );
                });

                if self.new_modal.schedule_kind != ScheduleKind::AtLogon {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Time (24h):").size(12.5).color(TEXT_SECONDARY));
                        ui.add(
                            egui::DragValue::new(&mut self.new_modal.hour)
                                .range(0..=23)
                                .custom_formatter(|n, _| format!("{:02}", n as u8)),
                        );
                        ui.label(":");
                        ui.add(
                            egui::DragValue::new(&mut self.new_modal.minute)
                                .range(0..=59)
                                .custom_formatter(|n, _| format!("{:02}", n as u8)),
                        );
                    });
                }

                ui.checkbox(
                    &mut self.new_modal.headless,
                    RichText::new("Run silently (no console window flash)").color(TEXT_PRIMARY),
                );

                ui.label(RichText::new("Description (optional)").size(12.5).color(TEXT_SECONDARY));
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_modal.description)
                        .hint_text("What does this automation do?")
                        .desired_width(f32::INFINITY),
                );

                if let Some(err) = &self.new_modal.error {
                    ui.label(RichText::new(err).color(RED_FG).size(12.5));
                }

                ui.add_space(6.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let create_btn = egui::Button::new(
                        RichText::new("Create Automation")
                            .color(Color32::WHITE)
                            .strong()
                            .size(13.0),
                    )
                    .fill(ACCENT_BLUE)
                    .corner_radius(CornerRadius::same(8))
                    .min_size(Vec2::new(0.0, 32.0));

                    if ui.add(create_btn).clicked() {
                        if self.new_modal.name.trim().is_empty() {
                            self.new_modal.error = Some("Please enter a name.".to_string());
                        } else if self.new_modal.command.trim().is_empty() {
                            self.new_modal.error =
                                Some("Please enter a command or script path.".to_string());
                        } else {
                            submit_req = Some(NewTaskRequest {
                                name: self.new_modal.name.trim().to_string(),
                                command: self.new_modal.command.trim().to_string(),
                                schedule_kind: self.new_modal.schedule_kind.clone(),
                                hour: self.new_modal.hour,
                                minute: self.new_modal.minute,
                                headless: self.new_modal.headless,
                                description: self.new_modal.description.trim().to_string(),
                            });
                        }
                    }

                    let cancel_btn = egui::Button::new(
                        RichText::new("Cancel").color(TEXT_SECONDARY).size(13.0),
                    )
                    .fill(BG_CARD)
                    .corner_radius(CornerRadius::same(8))
                    .min_size(Vec2::new(0.0, 32.0));
                    if ui.add(cancel_btn).clicked() {
                        self.new_modal.open = false;
                    }
                });
            });

        if !keep_open {
            self.new_modal.open = false;
        }

        if let Some(req) = submit_req {
            let display = req.name.replace('_', " ");
            self.new_modal.open = false;
            self.spawn_action(ctx, None, format!("Created {display}"), move || {
                tasks::create_task(&req)
            });
        }
    }
}

fn filter_pill(ui: &mut egui::Ui, label: &str, active: bool, on_click: impl FnOnce()) {
    let fill = if active {
        Color32::from_rgb(30, 58, 138)
    } else {
        BG_CARD
    };
    let fg = if active { Color32::WHITE } else { TEXT_SECONDARY };
    let stroke = if active {
        Stroke::new(1.0, ACCENT_CYAN.linear_multiply(0.6))
    } else {
        Stroke::new(1.0, BORDER_SUBTLE)
    };
    let btn = egui::Button::new(RichText::new(label).size(12.5).color(fg))
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(16))
        .min_size(Vec2::new(0.0, 28.0));
    if ui.add(btn).clicked() {
        on_click();
    }
}

fn status_badge(ui: &mut egui::Ui, state: &str) {
    let (fg, bg) = match state.to_lowercase().as_str() {
        "running" => (ACCENT_CYAN, CYAN_BG),
        "ready" => (GREEN_FG, GREEN_BG),
        "disabled" => (TEXT_SECONDARY, Color32::from_rgb(30, 41, 59)),
        _ => (TEXT_SECONDARY, Color32::from_rgb(30, 41, 59)),
    };
    badge(ui, state, fg, bg);
}

fn badge(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32) {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).strong().color(fg));
        });
}

fn detail_row(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [82.0, 18.0],
            egui::Label::new(RichText::new(label).size(12.0).color(TEXT_MUTED)),
        );
        ui.add(
            egui::Label::new(RichText::new(value).size(12.5).color(TEXT_PRIMARY)).wrap(),
        );
    });
    ui.add_space(4.0);
}

fn configure_theme(ctx: &egui::Context) {
    ctx.options_mut(|o| o.theme_preference = egui::ThemePreference::Dark);
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_CANVAS;
    visuals.window_fill = BG_PANEL;
    visuals.extreme_bg_color = Color32::from_rgb(13, 15, 21);
    visuals.widgets.inactive.bg_fill = BG_CARD;
    visuals.widgets.inactive.weak_bg_fill = BG_CARD;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.hovered.bg_fill = BG_CARD_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT_CYAN.linear_multiply(0.7));
    visuals.widgets.active.bg_fill = ACCENT_BLUE;
    visuals.selection.bg_fill = Color32::from_rgb(30, 64, 175);
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT_CYAN);
    ctx.set_visuals_of(egui::Theme::Dark, visuals.clone());
    ctx.set_visuals(visuals);
}

fn load_app_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Automations")
        .with_inner_size([920.0, 600.0])
        .with_min_inner_size([640.0, 420.0]);

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Automations",
        options,
        Box::new(|cc| Ok(Box::new(AutomationsApp::new(cc)))),
    )
}
