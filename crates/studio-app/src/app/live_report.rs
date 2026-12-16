use super::*;
use std::fmt::Write as _;

pub(in crate::app) const MAX_REPORT_CHAT_LOG: usize = 2_000;
const MAX_UNIQUE_VIEWER_IDS: usize = 50_000;
const MAX_GIFTER_RECORDS: usize = 1_024;
const MAX_ACTIVE_COMBOS: usize = 64;
const MAX_SAVED_REPORT_FILES: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::app) struct ReportChatEntry {
    pub elapsed_secs: u64,
    pub username: String,
    pub display_id: String,
    pub text: String,
    pub is_host: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::app) struct SupporterSummary {
    pub username: String,
    pub display_id: String,
    pub diamonds: u64,
    pub gift_items: u64,
}

#[derive(Debug, Clone, Default)]
struct GifterRecord {
    username: String,
    display_id: String,
    diamonds: u64,
    gift_items: u64,
}

#[derive(Debug, Clone)]
pub(in crate::app) struct LiveSessionInput {
    pub room_id: String,
    pub title: String,
    pub category: String,
    pub width: i32,
    pub height: i32,
    pub fps: i32,
    pub bitrate_kbps: i32,
}

#[derive(Debug)]
struct ActiveLiveSession {
    started_at: Instant,
    started_unix_secs: i64,
    input: LiveSessionInput,
    encoder: &'static str,
    peak_viewers: u64,
    unique_viewers: HashSet<String>,
    total_chat_messages: u64,
    chat_log: VecDeque<ReportChatEntry>,
    total_gift_items: u64,
    gifters: HashMap<String, GifterRecord>,
    active_combos: VecDeque<(String, u64, u64)>,
    telemetry_samples: u64,
    sum_bitrate_kbps: f64,
    peak_bitrate_kbps: f64,
    sum_fps: f64,
    last_total_drops: u64,
    sum_delay_ms: u64,
    peak_delay_ms: u64,
    sum_cpu_pct: f64,
    peak_cpu_pct: f64,
    sum_gpu_pct: f64,
    peak_gpu_pct: f64,
    auto_adapt_steps: u32,
}

#[derive(Debug, Clone, Copy)]
pub(in crate::app) struct LiveTelemetrySample {
    pub send_bitrate_kbps: f64,
    pub enc_fps: f64,
    pub total_drops: i64,
    pub delay_ms: i64,
    pub cpu_percent: f64,
    pub gpu_percent: f64,
    pub adapted: bool,
}

#[derive(Debug, Clone)]
pub(in crate::app) struct CompletedLiveReport {
    pub duration_secs: u64,
    pub title: String,
    pub category: String,
    pub width: i32,
    pub height: i32,
    pub target_fps: i32,
    pub target_bitrate_kbps: i32,
    pub encoder: String,
    pub ended_cleanly: bool,
    pub end_note: String,
    pub peak_viewers: u64,
    pub unique_viewers: u64,
    pub total_chat_messages: u64,
    pub total_likes: u64,
    pub total_diamonds: u64,
    pub total_gift_items: u64,
    pub new_followers: u64,
    pub shares: u64,
    pub telemetry_samples: u64,
    pub avg_bitrate_kbps: u64,
    pub peak_bitrate_kbps: u64,
    pub avg_fps: f64,
    pub total_drops: u64,
    pub avg_delay_ms: u64,
    pub peak_delay_ms: u64,
    pub avg_cpu_pct: f64,
    pub peak_cpu_pct: f64,
    pub avg_gpu_pct: f64,
    pub peak_gpu_pct: f64,
    pub auto_adapt_steps: u32,
    pub top_supporters: Vec<SupporterSummary>,
    pub chat_log: Vec<ReportChatEntry>,
    pub summary_text: String,
    pub chat_text: String,
    pub saved_file_name: Option<String>,
}

pub(in crate::app) struct LiveReportTracker {
    pub(in crate::app) open: bool,
    active: Option<ActiveLiveSession>,
    last_report: Option<CompletedLiveReport>,
    chat_filter: String,
    copied_label: Option<(&'static str, Instant)>,
}

pub(in crate::app) fn stream_reports_dir(project_root: &Path) -> PathBuf {
    userdata_dir(project_root).join("stream_reports")
}

pub(in crate::app) fn format_duration_hms(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

fn format_chat_offset(secs: u64) -> String {
    if secs >= 3600 {
        format_duration_hms(secs)
    } else {
        format!("{:02}:{:02}", secs / 60, secs % 60)
    }
}

impl LiveReportTracker {
    pub(in crate::app) fn new() -> Self {
        Self {
            open: false,
            active: None,
            last_report: None,
            chat_filter: String::new(),
            copied_label: None,
        }
    }

    pub(in crate::app) fn begin_session(&mut self, input: LiveSessionInput) {
        self.open = false;
        self.chat_filter.clear();
        self.copied_label = None;
        self.active = Some(ActiveLiveSession {
            started_at: Instant::now(),
            started_unix_secs: now_unix_secs(),
            input,
            encoder: "",
            peak_viewers: 0,
            unique_viewers: HashSet::new(),
            total_chat_messages: 0,
            chat_log: VecDeque::new(),
            total_gift_items: 0,
            gifters: HashMap::new(),
            active_combos: VecDeque::new(),
            telemetry_samples: 0,
            sum_bitrate_kbps: 0.0,
            peak_bitrate_kbps: 0.0,
            sum_fps: 0.0,
            last_total_drops: 0,
            sum_delay_ms: 0,
            peak_delay_ms: 0,
            sum_cpu_pct: 0.0,
            peak_cpu_pct: 0.0,
            sum_gpu_pct: 0.0,
            peak_gpu_pct: 0.0,
            auto_adapt_steps: 0,
        });
    }

    pub(in crate::app) fn record_encoder(&mut self, encoder: &'static str) {
        if let Some(active) = &mut self.active
            && !encoder.is_empty()
            && encoder != "unknown encoder"
        {
            active.encoder = encoder;
        }
    }

    pub(in crate::app) fn record_telemetry(&mut self, sample: LiveTelemetrySample) {
        let Some(active) = &mut self.active else {
            return;
        };
        active.telemetry_samples = active.telemetry_samples.saturating_add(1);
        let br = sample.send_bitrate_kbps.max(0.0);
        let fps = sample.enc_fps.max(0.0);
        let drops = sample.total_drops.max(0) as u64;
        let delay = sample.delay_ms.max(0) as u64;
        let cpu = sample.cpu_percent.clamp(0.0, 100.0);
        let gpu = sample.gpu_percent.clamp(0.0, 100.0);

        active.sum_bitrate_kbps += br;
        active.peak_bitrate_kbps = active.peak_bitrate_kbps.max(br);
        active.sum_fps += fps;
        active.last_total_drops = active.last_total_drops.max(drops);
        active.sum_delay_ms = active.sum_delay_ms.saturating_add(delay);
        active.peak_delay_ms = active.peak_delay_ms.max(delay);
        active.sum_cpu_pct += cpu;
        active.peak_cpu_pct = active.peak_cpu_pct.max(cpu);
        active.sum_gpu_pct += gpu;
        active.peak_gpu_pct = active.peak_gpu_pct.max(gpu);
        if sample.adapted {
            active.auto_adapt_steps = active.auto_adapt_steps.saturating_add(1);
        }
    }

    pub(in crate::app) fn record_host_chat(&mut self, nickname: &str, content: &str) {
        let Some(active) = &mut self.active else {
            return;
        };
        let text = content.trim();
        if text.is_empty() {
            return;
        }
        let username = if nickname.trim().is_empty() {
            "Host"
        } else {
            nickname.trim()
        };
        let elapsed_secs = active.started_at.elapsed().as_secs();
        active.push_chat(ReportChatEntry {
            elapsed_secs,
            username: username.to_string(),
            display_id: String::new(),
            text: text.to_string(),
            is_host: true,
        });
    }

    pub(in crate::app) fn record_im_events(&mut self, data: &Value, host_uid: &str) {
        let Some(active) = &mut self.active else {
            return;
        };
        if let Some(v) = data["viewerCount"].as_u64() {
            active.peak_viewers = active.peak_viewers.max(v);
        }
        let Some(events) = data["events"].as_array() else {
            return;
        };
        let elapsed_secs = active.started_at.elapsed().as_secs();
        for ev in events {
            let kind = ev["kind"].as_str().unwrap_or("");
            let user_id = ev["userId"].as_str().unwrap_or("").trim();
            let display_id = ev["displayId"].as_str().unwrap_or("").trim();
            let username = ev["username"]
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("Viewer");

            let viewer_key = if !user_id.is_empty() {
                user_id
            } else {
                display_id
            };
            if !viewer_key.is_empty()
                && (host_uid.is_empty() || viewer_key != host_uid)
                && active.unique_viewers.len() < MAX_UNIQUE_VIEWER_IDS
            {
                active.unique_viewers.insert(viewer_key.to_string());
            }

            match kind {
                "chat" => {
                    let text = ev["text"].as_str().unwrap_or("").trim();
                    if text.is_empty() || (!host_uid.is_empty() && user_id == host_uid) {
                        continue;
                    }
                    active.push_chat(ReportChatEntry {
                        elapsed_secs,
                        username: username.to_string(),
                        display_id: display_id.to_string(),
                        text: text.to_string(),
                        is_host: false,
                    });
                }
                "gift" => {
                    let gift_id = ev["giftId"].as_str().unwrap_or("").trim();
                    let group_id = ev["groupId"].as_str().unwrap_or("").trim();
                    let count = ev["count"].as_u64().unwrap_or(1).max(1);
                    let diamonds = ev["diamonds"].as_u64().unwrap_or(0);
                    let is_combo = ev["isCombo"].as_bool().unwrap_or(false);
                    let repeat_end = ev["repeatEnd"].as_bool().unwrap_or(false);

                    let (delta_count, delta_diamonds) = if is_combo && !viewer_key.is_empty() {
                        let combo_key = format!("{viewer_key}:{gift_id}:{group_id}");
                        if let Some(pos) = active
                            .active_combos
                            .iter()
                            .position(|(k, _, _)| k == &combo_key)
                        {
                            let (_, prev_c, prev_d) = active.active_combos[pos];
                            let dc = count.saturating_sub(prev_c);
                            let dd = diamonds.saturating_sub(prev_d);
                            if repeat_end {
                                active.active_combos.remove(pos);
                            } else {
                                active.active_combos[pos].1 = prev_c.max(count);
                                active.active_combos[pos].2 = prev_d.max(diamonds);
                            }
                            (dc, dd)
                        } else {
                            if !repeat_end {
                                if active.active_combos.len() >= MAX_ACTIVE_COMBOS {
                                    active.active_combos.pop_front();
                                }
                                active.active_combos.push_back((combo_key, count, diamonds));
                            }
                            (count, diamonds)
                        }
                    } else {
                        (count, diamonds)
                    };

                    active.total_gift_items = active.total_gift_items.saturating_add(delta_count);
                    if !viewer_key.is_empty()
                        && (active.gifters.contains_key(viewer_key)
                            || active.gifters.len() < MAX_GIFTER_RECORDS)
                    {
                        let entry =
                            active
                                .gifters
                                .entry(viewer_key.to_string())
                                .or_insert_with(|| GifterRecord {
                                    username: username.to_string(),
                                    display_id: display_id.to_string(),
                                    diamonds: 0,
                                    gift_items: 0,
                                });
                        if !username.is_empty() {
                            entry.username = username.to_string();
                        }
                        if !display_id.is_empty() {
                            entry.display_id = display_id.to_string();
                        }
                        entry.diamonds = entry.diamonds.saturating_add(delta_diamonds);
                        entry.gift_items = entry.gift_items.saturating_add(delta_count);
                    }
                }
                _ => {}
            }
        }
    }

    pub(in crate::app) fn finish_session(
        &mut self,
        feed: &LiveFeedState,
        dropped_reason: Option<&str>,
        project_root: &Path,
        open_modal: bool,
    ) {
        let Some(active) = self.active.take() else {
            return;
        };
        let duration_secs = active.started_at.elapsed().as_secs().max(1);
        let ended_unix_secs = now_unix_secs().max(active.started_unix_secs + 1);
        let samples = active.telemetry_samples;
        let avg_bitrate_kbps = if samples > 0 {
            (active.sum_bitrate_kbps / samples as f64).round() as u64
        } else {
            0
        };
        let avg_fps = if samples > 0 {
            active.sum_fps / samples as f64
        } else {
            0.0
        };
        let avg_delay_ms = if samples > 0 {
            active.sum_delay_ms / samples
        } else {
            0
        };
        let avg_cpu_pct = if samples > 0 {
            active.sum_cpu_pct / samples as f64
        } else {
            0.0
        };
        let avg_gpu_pct = if samples > 0 {
            active.sum_gpu_pct / samples as f64
        } else {
            0.0
        };

        let mut supporters: Vec<SupporterSummary> = active
            .gifters
            .into_values()
            .filter(|g| g.diamonds > 0 || g.gift_items > 0)
            .map(|g| SupporterSummary {
                username: g.username,
                display_id: g.display_id,
                diamonds: g.diamonds,
                gift_items: g.gift_items,
            })
            .collect();
        supporters.sort_by(|a, b| {
            b.diamonds
                .cmp(&a.diamonds)
                .then_with(|| b.gift_items.cmp(&a.gift_items))
                .then_with(|| a.username.cmp(&b.username))
        });
        supporters.truncate(5);

        let sum_gifter_diamonds: u64 = supporters.iter().map(|s| s.diamonds).sum();
        let total_diamonds = feed.total_diamonds.max(sum_gifter_diamonds);
        let unique_viewers = (active.unique_viewers.len().max(feed.known_user_count()) as u64)
            .max(active.peak_viewers);
        let peak_viewers = active.peak_viewers.max(feed.viewer_count);
        let title = if active.input.title.trim().is_empty() {
            "TikTok LIVE".to_string()
        } else {
            active.input.title.trim().to_string()
        };
        let encoder = if active.encoder.is_empty() {
            "Auto".to_string()
        } else {
            active.encoder.to_string()
        };
        let (ended_cleanly, end_note) = match dropped_reason {
            Some(reason) if !reason.trim().is_empty() => (false, reason.trim().to_string()),
            _ => (true, "Broadcast ended normally".to_string()),
        };
        let _ = &active.input.room_id;

        let chat_log: Vec<ReportChatEntry> = active.chat_log.into_iter().collect();
        let mut report = CompletedLiveReport {
            duration_secs,
            title,
            category: active.input.category.trim().to_string(),
            width: active.input.width,
            height: active.input.height,
            target_fps: active.input.fps,
            target_bitrate_kbps: active.input.bitrate_kbps,
            encoder,
            ended_cleanly,
            end_note,
            peak_viewers,
            unique_viewers,
            total_chat_messages: active.total_chat_messages,
            total_likes: feed.total_likes,
            total_diamonds,
            total_gift_items: active.total_gift_items,
            new_followers: feed.follow_count,
            shares: feed.share_count,
            telemetry_samples: samples,
            avg_bitrate_kbps,
            peak_bitrate_kbps: active.peak_bitrate_kbps.round() as u64,
            avg_fps,
            total_drops: active.last_total_drops,
            avg_delay_ms,
            peak_delay_ms: active.peak_delay_ms,
            avg_cpu_pct,
            peak_cpu_pct: active.peak_cpu_pct,
            avg_gpu_pct,
            peak_gpu_pct: active.peak_gpu_pct,
            auto_adapt_steps: active.auto_adapt_steps,
            top_supporters: supporters,
            chat_log,
            summary_text: String::new(),
            chat_text: String::new(),
            saved_file_name: None,
        };
        report.summary_text = build_summary_markdown(&report);
        report.chat_text = build_chat_transcript_text(&report.chat_log);
        let full_md = build_full_report_markdown(&report);
        let reports_dir = stream_reports_dir(project_root);
        if let Ok(file_name) = write_and_prune_report_file(&reports_dir, ended_unix_secs, &full_md)
        {
            report.saved_file_name = Some(file_name);
        }

        self.chat_filter.clear();
        self.copied_label = None;
        self.last_report = Some(report);
        if open_modal {
            self.open = true;
        }
    }

    pub(in crate::app) fn show(&mut self, ctx: &egui::Context, project_root: &Path) {
        if !self.open {
            return;
        }
        let mut open = self.open;
        let mut close_clicked = false;
        let mut open_folder = false;
        let reports_dir = stream_reports_dir(project_root);
        let has_reports_folder = reports_dir.is_dir();

        show_studio_modal(
            ctx,
            "post_live_summary",
            "LIVE Summary",
            Some(ObsIcon::Monitor),
            684.0,
            &mut open,
            |ui, width| {
                let Some(rep) = &self.last_report else {
                    ui.label(
                        RichText::new("No completed broadcast in this session yet.")
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(
                            "A summary opens automatically whenever a LIVE stream ends, and full transcripts are saved locally in stream_reports.",
                        )
                        .color(TEXT_SECONDARY)
                        .size(12.0),
                    );
                    modal_footer_sep(ui, width);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if modal_primary_button(ui, "Done", true).clicked() {
                            close_clicked = true;
                        }
                        if has_reports_folder && modal_secondary_button(ui, "Open Folder").clicked()
                        {
                            open_folder = true;
                        }
                    });
                    return;
                };

                // Header Banner: Title + Output Info on left, Status Pill on right
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        let heading = if rep.category.is_empty() {
                            rep.title.clone()
                        } else {
                            format!("{}  ·  {}", rep.title, rep.category)
                        };
                        ui.label(
                            RichText::new(heading)
                                .strong()
                                .size(14.0)
                                .color(TEXT_PRIMARY),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{}x{} @ {} FPS ({} kbps target)  ·  {}",
                                rep.width,
                                rep.height,
                                rep.target_fps,
                                rep.target_bitrate_kbps,
                                rep.encoder
                            ))
                            .color(TEXT_SECONDARY)
                            .size(11.5),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (dot, bg, border, txt, label) = if rep.ended_cleanly {
                            (
                                STATE_EMERALD,
                                Color32::from_rgb(16, 36, 29),
                                Color32::from_rgb(26, 66, 52),
                                STATE_EMERALD,
                                format!("Completed · {}", format_duration_hms(rep.duration_secs)),
                            )
                        } else {
                            (
                                STATE_AMBER,
                                Color32::from_rgb(44, 30, 14),
                                Color32::from_rgb(82, 54, 22),
                                STATE_AMBER,
                                format!("Interrupted · {}", format_duration_hms(rep.duration_secs)),
                            )
                        };
                        let _ = paint_status_pill(ui, dot, bg, border, txt, &label);
                    });
                });
                if !rep.ended_cleanly {
                    ui.add_space(4.0);
                    ui.label(RichText::new(&rep.end_note).color(STATE_AMBER).size(11.5));
                }

                ui.add_space(8.0);

                // 6 KPI Cards (2 rows x 3 columns)
                let gap = 8.0_f32;
                let card_w = ((width - gap * 2.0) / 3.0).floor().max(150.0);
                let fps_kbps = if rep.telemetry_samples > 0 {
                    format!("{:.0} FPS · {} kbps", rep.avg_fps, rep.avg_bitrate_kbps)
                } else {
                    format!("{} FPS target", rep.target_fps)
                };
                let health_sub = if rep.telemetry_samples > 0 {
                    format!(
                        "{} drops · CPU {:.0}% / GPU {:.0}%",
                        rep.total_drops, rep.avg_cpu_pct, rep.avg_gpu_pct
                    )
                } else {
                    "No encoder samples recorded".to_string()
                };
                let cards_row1 = [
                    (
                        "Duration",
                        format_duration_hms(rep.duration_secs),
                        format!("{}x{} output", rep.width, rep.height),
                    ),
                    (
                        "Viewers",
                        format!("{} peak", format_compact_count(rep.peak_viewers)),
                        format!(
                            "{} unique viewers",
                            format_compact_count(rep.unique_viewers)
                        ),
                    ),
                    (
                        "Live Chat",
                        format!("{} messages", format_compact_count(rep.total_chat_messages)),
                        format!("{} saved in transcript", rep.chat_log.len()),
                    ),
                ];
                let cards_row2 = [
                    (
                        "Diamonds & Gifts",
                        format!("{} diamonds", format_compact_count(rep.total_diamonds)),
                        format!(
                            "{} gifts received",
                            format_compact_count(rep.total_gift_items)
                        ),
                    ),
                    (
                        "Engagement",
                        format!("{} likes", format_compact_count(rep.total_likes)),
                        format!(
                            "+{} followers · {} shares",
                            format_compact_count(rep.new_followers),
                            format_compact_count(rep.shares)
                        ),
                    ),
                    ("Stream Health", fps_kbps, health_sub),
                ];

                for row in [&cards_row1, &cards_row2] {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for (title, primary, sub) in row {
                            paint_kpi_card(ui, card_w, title, primary, sub);
                        }
                    });
                    ui.add_space(6.0);
                }

                // Top Supporters strip (when gifts were received)
                if !rep.top_supporters.is_empty() {
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new("Top Supporters")
                            .strong()
                            .size(12.0)
                            .color(TEXT_PRIMARY),
                    );
                    ui.add_space(3.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                        for (idx, s) in rep.top_supporters.iter().enumerate() {
                            let who = if s.display_id.is_empty() {
                                s.username.clone()
                            } else {
                                format!("{} (@{})", s.username, s.display_id)
                            };
                            let badge = format!(
                                "#{} {} · {} diamonds ({} gifts)",
                                idx + 1,
                                who,
                                s.diamonds,
                                s.gift_items
                            );
                            egui::Frame::new()
                                .fill(BG_SURFACE)
                                .stroke(Stroke::new(1.0_f32, BORDER_CONTROL))
                                .corner_radius(CornerRadius::same(4))
                                .inner_margin(Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(badge).size(11.0).color(TEXT_PRIMARY));
                                });
                        }
                    });
                    ui.add_space(6.0);
                }

                // Searchable Chat Transcript
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Chat Transcript")
                            .strong()
                            .size(12.0)
                            .color(TEXT_PRIMARY),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.chat_filter)
                                .hint_text("Filter chat...")
                                .desired_width(190.0)
                                .margin(Margin::symmetric(8, 4)),
                        );
                    });
                });
                ui.add_space(4.0);

                let needle = self.chat_filter.trim().to_lowercase();
                egui::Frame::new()
                    .fill(BG_STAGE)
                    .stroke(Stroke::new(1.0_f32, BORDER_DOCK))
                    .corner_radius(CornerRadius::same(5))
                    .inner_margin(Margin::same(8))
                    .show(ui, |ui| {
                        ui.set_width((width - 18.0).max(200.0));
                        if rep.chat_log.is_empty() {
                            ui.label(
                                RichText::new("No chat messages during this broadcast.")
                                    .color(TEXT_MUTED)
                                    .size(11.5),
                            );
                        } else {
                            egui::ScrollArea::vertical()
                                .id_salt("post_live_chat_transcript_scroll")
                                .max_height(165.0)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.y = 3.0;
                                    let mut shown = 0usize;
                                    for entry in &rep.chat_log {
                                        if !needle.is_empty()
                                            && !entry.username.to_lowercase().contains(&needle)
                                            && !entry.display_id.to_lowercase().contains(&needle)
                                            && !entry.text.to_lowercase().contains(&needle)
                                        {
                                            continue;
                                        }
                                        shown += 1;
                                        ui.horizontal_wrapped(|ui| {
                                            ui.spacing_mut().item_spacing.x = 5.0;
                                            ui.label(
                                                RichText::new(format!(
                                                    "[{}]",
                                                    format_chat_offset(entry.elapsed_secs)
                                                ))
                                                .monospace()
                                                .size(11.0)
                                                .color(TEXT_MUTED),
                                            );
                                            let author = if entry.is_host {
                                                format!("{} [HOST]:", entry.username)
                                            } else if entry.display_id.is_empty() {
                                                format!("{}:", entry.username)
                                            } else {
                                                format!(
                                                    "{} (@{}):",
                                                    entry.username, entry.display_id
                                                )
                                            };
                                            ui.label(
                                                RichText::new(author).strong().size(11.5).color(
                                                    if entry.is_host {
                                                        STATE_EMERALD
                                                    } else {
                                                        Color32::from_rgb(125, 211, 252)
                                                    },
                                                ),
                                            );
                                            ui.label(
                                                RichText::new(&entry.text)
                                                    .size(11.5)
                                                    .color(TEXT_PRIMARY),
                                            );
                                        });
                                    }
                                    if shown == 0 {
                                        ui.label(
                                            RichText::new("No matching messages.")
                                                .color(TEXT_MUTED)
                                                .size(11.5),
                                        );
                                    }
                                });
                        }
                    });

                if let Some(ref fname) = rep.saved_file_name {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!("Saved locally to stream_reports/{fname}"))
                            .color(TEXT_MUTED)
                            .size(11.0),
                    );
                }

                modal_footer_sep(ui, width);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if modal_secondary_button(ui, "Copy Summary").clicked() {
                        ctx.copy_text(rep.summary_text.clone());
                        self.copied_label = Some(("Summary copied", Instant::now()));
                        ctx.request_repaint_after(Duration::from_secs(2));
                    }
                    if ui
                        .add_enabled(
                            !rep.chat_log.is_empty(),
                            egui::Button::new(RichText::new("Copy Chat").size(12.0))
                                .min_size(Vec2::new(88.0, 28.0)),
                        )
                        .clicked()
                    {
                        ctx.copy_text(rep.chat_text.clone());
                        self.copied_label = Some(("Chat copied", Instant::now()));
                        ctx.request_repaint_after(Duration::from_secs(2));
                    }
                    if has_reports_folder && modal_secondary_button(ui, "Open Folder").clicked() {
                        open_folder = true;
                    }
                    if let Some((msg, at)) = self.copied_label
                        && at.elapsed() < Duration::from_secs(2)
                    {
                        ui.label(RichText::new(msg).color(STATE_EMERALD).size(11.5));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if modal_primary_button(ui, "Done", true).clicked() {
                            close_clicked = true;
                        }
                    });
                });
            },
        );

        if close_clicked {
            open = false;
        }
        self.open = open;

        if open_folder && reports_dir.is_dir() {
            let _ = Command::new("explorer.exe").arg(&reports_dir).spawn();
        }
    }
}

impl ActiveLiveSession {
    fn push_chat(&mut self, entry: ReportChatEntry) {
        self.total_chat_messages = self.total_chat_messages.saturating_add(1);
        if self.chat_log.len() >= MAX_REPORT_CHAT_LOG {
            self.chat_log.pop_front();
        }
        self.chat_log.push_back(entry);
    }
}

fn paint_kpi_card(ui: &mut egui::Ui, width: f32, label: &str, primary: &str, sub: &str) {
    egui::Frame::new()
        .fill(BG_STAGE)
        .stroke(Stroke::new(1.0_f32, BORDER_DOCK))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width((width - 22.0).max(90.0));
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(RichText::new(label).color(TEXT_MUTED).size(11.0));
            ui.label(
                RichText::new(primary)
                    .strong()
                    .color(TEXT_PRIMARY)
                    .size(14.5),
            );
            ui.label(RichText::new(sub).color(TEXT_SECONDARY).size(11.0));
        });
}

fn build_chat_transcript_text(entries: &[ReportChatEntry]) -> String {
    let mut out = String::new();
    for entry in entries {
        let who = if entry.is_host {
            format!("{} [HOST]", entry.username)
        } else if entry.display_id.is_empty() {
            entry.username.clone()
        } else {
            format!("{} (@{})", entry.username, entry.display_id)
        };
        let _ = writeln!(
            out,
            "[{}] {}: {}",
            format_chat_offset(entry.elapsed_secs),
            who,
            entry.text
        );
    }
    out
}

fn build_summary_markdown(rep: &CompletedLiveReport) -> String {
    let mut s = String::new();
    let status = if rep.ended_cleanly {
        "Completed"
    } else {
        "Interrupted"
    };
    let _ = writeln!(
        s,
        "TikTok LIVE Studio Lite v{} — LIVE Summary",
        env!("CARGO_PKG_VERSION")
    );
    if rep.category.is_empty() {
        let _ = writeln!(s, "Title: {}", rep.title);
    } else {
        let _ = writeln!(s, "Title: {} ({})", rep.title, rep.category);
    }
    let _ = writeln!(
        s,
        "Status: {} | Duration: {}",
        status,
        format_duration_hms(rep.duration_secs)
    );
    let _ = writeln!(
        s,
        "Output: {}x{} @ {} FPS ({} kbps target) | Encoder: {}",
        rep.width, rep.height, rep.target_fps, rep.target_bitrate_kbps, rep.encoder
    );
    let _ = writeln!(
        s,
        "Viewers: {} peak / {} unique | Chat: {} messages",
        rep.peak_viewers, rep.unique_viewers, rep.total_chat_messages
    );
    let _ = writeln!(
        s,
        "Engagement: {} likes | {} diamonds ({} gifts) | +{} followers | {} shares",
        rep.total_likes, rep.total_diamonds, rep.total_gift_items, rep.new_followers, rep.shares
    );
    if rep.telemetry_samples > 0 {
        let _ = writeln!(
            s,
            "Performance: {:.1} avg FPS | {} avg kbps ({} peak) | {} dropped frames | {} ms avg delay ({} ms peak) | CPU {:.0}% ({:.0}% peak) | GPU {:.0}% ({:.0}% peak)",
            rep.avg_fps,
            rep.avg_bitrate_kbps,
            rep.peak_bitrate_kbps,
            rep.total_drops,
            rep.avg_delay_ms,
            rep.peak_delay_ms,
            rep.avg_cpu_pct,
            rep.peak_cpu_pct,
            rep.avg_gpu_pct,
            rep.peak_gpu_pct,
        );
        if rep.auto_adapt_steps > 0 {
            let _ = writeln!(s, "Auto-Adapt adjustments: {}", rep.auto_adapt_steps);
        }
    }
    if !rep.top_supporters.is_empty() {
        let _ = writeln!(s, "Top Supporters:");
        for (i, sup) in rep.top_supporters.iter().enumerate() {
            let who = if sup.display_id.is_empty() {
                sup.username.clone()
            } else {
                format!("{} (@{})", sup.username, sup.display_id)
            };
            let _ = writeln!(
                s,
                "  {}. {} — {} diamonds ({} gifts)",
                i + 1,
                who,
                sup.diamonds,
                sup.gift_items
            );
        }
    }
    s
}

fn build_full_report_markdown(rep: &CompletedLiveReport) -> String {
    let mut md = String::new();
    let _ = writeln!(md, "# LIVE Summary — {}\n", rep.title);
    md.push_str("```\n");
    md.push_str(&rep.summary_text);
    md.push_str("```\n\n");
    let _ = writeln!(
        md,
        "## Chat Transcript ({} saved / {} total)\n",
        rep.chat_log.len(),
        rep.total_chat_messages
    );
    if rep.chat_log.is_empty() {
        md.push_str("_No chat messages recorded during this broadcast._\n");
    } else {
        md.push_str(&rep.chat_text);
    }
    md
}

fn write_and_prune_report_file(
    reports_dir: &Path,
    ended_unix_secs: i64,
    markdown: &str,
) -> std::io::Result<String> {
    std::fs::create_dir_all(reports_dir)?;
    let mut seq = 0u32;
    let (file_name, final_path) = loop {
        let name = if seq == 0 {
            format!("live_report_{ended_unix_secs}.md")
        } else {
            format!("live_report_{ended_unix_secs}_{seq}.md")
        };
        let candidate = reports_dir.join(&name);
        if !candidate.exists() {
            break (name, candidate);
        }
        seq += 1;
    };

    let tmp = reports_dir.join(format!(
        ".live_report_{ended_unix_secs}_{}.tmp",
        std::process::id()
    ));
    std::fs::write(&tmp, markdown.as_bytes())?;
    if let Err(err) = std::fs::rename(&tmp, &final_path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err);
    }

    if let Ok(entries) = std::fs::read_dir(reports_dir) {
        let mut managed: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| {
                p.is_file()
                    && p.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.starts_with("live_report_") && n.ends_with(".md"))
            })
            .collect();
        if managed.len() > MAX_SAVED_REPORT_FILES {
            managed.sort();
            let remove_count = managed.len() - MAX_SAVED_REPORT_FILES;
            for old in managed.into_iter().take(remove_count) {
                let _ = std::fs::remove_file(old);
            }
        }
    }

    Ok(file_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_report_preserves_all_chat_despite_join_and_like_flood_and_deduplicates_gift_combos() {
        let tmp = std::env::temp_dir().join(format!(
            "ttl_live_report_test_{}_{}",
            std::process::id(),
            now_unix_ms()
        ));
        let _ = std::fs::create_dir_all(&tmp);

        let mut tracker = LiveReportTracker::new();
        let mut feed = LiveFeedState::default();
        tracker.begin_session(LiveSessionInput {
            room_id: "room_1".into(),
            title: "Minecraft Hardcore".into(),
            category: "Minecraft".into(),
            width: 1920,
            height: 1080,
            fps: 60,
            bitrate_kbps: 6000,
        });
        tracker.record_encoder("H264 NVENC");

        // Early chat message before a 600-event Join/Like flood
        let early_batch = json!({
            "viewerCount": 42,
            "totalLikes": 10,
            "events": [
                {
                    "kind": "chat",
                    "msgId": "1",
                    "userId": "u_early",
                    "username": "Panorama",
                    "displayId": "panorama.zone",
                    "text": "awal stream hadir bang"
                }
            ]
        });
        feed.ingest_im_events(&early_batch, "host_uid");
        tracker.record_im_events(&early_batch, "host_uid");
        tracker.record_host_chat("Hayzeed", "halo selamat datang!");

        // Flood 600 joins & likes (exceeds MAX_LIVE_FEED_ITEMS = 300 in UI feed!)
        for i in 0..600 {
            let flood = json!({
                "viewerCount": 85,
                "totalLikes": 10 + i,
                "events": [
                    {
                        "kind": if i % 2 == 0 { "join" } else { "like" },
                        "msgId": format!("f_{i}"),
                        "userId": format!("u_{i}"),
                        "username": format!("Viewer{i}"),
                        "displayId": format!("viewer_{i}")
                    }
                ]
            });
            feed.ingest_im_events(&flood, "host_uid");
            tracker.record_im_events(&flood, "host_uid");
        }

        // Multi-step gift combo streak (1 -> 3 -> 5 Roses = 5 diamonds total, NOT 1+3+5=9!)
        for (cnt, end) in [(1, false), (3, false), (5, true)] {
            let gift_ev = json!({
                "events": [{
                    "kind": "gift",
                    "msgId": format!("g_{cnt}"),
                    "userId": "u_supporter",
                    "username": "TIPS ANIMASI",
                    "displayId": "tipsanimasi3",
                    "giftId": "5655",
                    "giftName": "Rose",
                    "groupId": "grp_1",
                    "count": cnt,
                    "diamonds": cnt,
                    "isCombo": true,
                    "repeatEnd": end
                }]
            });
            feed.ingest_im_events(&gift_ev, "host_uid");
            tracker.record_im_events(&gift_ev, "host_uid");
        }

        // Late chat + follow + share
        let late_batch = json!({
            "viewerCount": 60,
            "totalLikes": 1250,
            "events": [
                {
                    "kind": "follow",
                    "msgId": "fol_1",
                    "userId": "u_fol",
                    "username": "NewFan",
                    "displayId": "newfan1"
                },
                {
                    "kind": "share",
                    "msgId": "sh_1",
                    "userId": "u_early",
                    "username": "Panorama",
                    "displayId": "panorama.zone"
                },
                {
                    "kind": "chat",
                    "msgId": "999",
                    "userId": "u_late",
                    "username": "drazen",
                    "displayId": "drazen7777",
                    "text": "akhir stream mantap"
                }
            ]
        });
        feed.ingest_im_events(&late_batch, "host_uid");
        tracker.record_im_events(&late_batch, "host_uid");

        tracker.record_telemetry(LiveTelemetrySample {
            send_bitrate_kbps: 5900.0,
            enc_fps: 60.0,
            total_drops: 2,
            delay_ms: 35,
            cpu_percent: 18.0,
            gpu_percent: 26.0,
            adapted: false,
        });
        tracker.record_telemetry(LiveTelemetrySample {
            send_bitrate_kbps: 6100.0,
            enc_fps: 59.0,
            total_drops: 4,
            delay_ms: 45,
            cpu_percent: 22.0,
            gpu_percent: 30.0,
            adapted: true,
        });

        tracker.finish_session(&feed, None, &tmp, true);
        assert!(tracker.open);
        let rep = tracker.last_report.as_ref().expect("completed report");

        // UI feed evicted early chat after 600 joins/likes, but LiveReportTracker kept 100% of chats!
        assert_eq!(rep.total_chat_messages, 3);
        assert_eq!(rep.chat_log.len(), 3);
        assert_eq!(rep.chat_log[0].text, "awal stream hadir bang");
        assert!(rep.chat_log[1].is_host);
        assert_eq!(rep.chat_log[1].text, "halo selamat datang!");
        assert_eq!(rep.chat_log[2].text, "akhir stream mantap");

        assert_eq!(rep.peak_viewers, 85);
        assert!(rep.unique_viewers >= 603);
        assert_eq!(rep.total_likes, 1250);
        assert_eq!(rep.total_diamonds, 5);
        assert_eq!(rep.total_gift_items, 5);
        assert_eq!(rep.new_followers, 1);
        assert_eq!(rep.shares, 1);
        assert_eq!(rep.top_supporters.len(), 1);
        assert_eq!(rep.top_supporters[0].diamonds, 5);
        assert_eq!(rep.avg_bitrate_kbps, 6000);
        assert_eq!(rep.total_drops, 4);
        assert_eq!(rep.encoder, "H264 NVENC");
        assert!(rep.saved_file_name.is_some());

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn saved_report_rotation_writes_markdown_and_keeps_at_most_twenty_files() {
        let dir = std::env::temp_dir().join(format!(
            "ttl_report_prune_{}_{}",
            std::process::id(),
            now_unix_ms()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("keep_note.txt"), b"keep").unwrap();

        for i in 0..24 {
            let name = write_and_prune_report_file(&dir, 1_797_400_000 + i, "# Summary\n").unwrap();
            assert!(name.starts_with("live_report_"));
        }

        let md_count = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| {
                e.file_name()
                    .to_str()
                    .is_some_and(|n| n.starts_with("live_report_") && n.ends_with(".md"))
            })
            .count();
        assert_eq!(md_count, MAX_SAVED_REPORT_FILES);
        assert!(dir.join("keep_note.txt").is_file());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn live_report_modal_renders_empty_and_completed_states_in_headless_egui() {
        let tmp = std::env::temp_dir().join(format!(
            "ttl_live_report_ui_{}_{}",
            std::process::id(),
            now_unix_ms()
        ));
        let _ = std::fs::create_dir_all(&tmp);

        let ctx = egui::Context::default();
        configure_studio_theme(&ctx);
        let mut tracker = LiveReportTracker::new();
        tracker.open = true;

        // Pass 1: empty state before any broadcast
        ctx.begin_pass(egui::RawInput::default());
        tracker.show(&ctx, &tmp);
        let _ = ctx.end_pass();
        assert!(tracker.open);

        // Pass 2: completed broadcast with top supporters and chat filter
        let mut feed = LiveFeedState::default();
        tracker.begin_session(LiveSessionInput {
            room_id: "r1".into(),
            title: "Test Stream".into(),
            category: "Minecraft".into(),
            width: 1920,
            height: 1080,
            fps: 60,
            bitrate_kbps: 6000,
        });
        let batch = json!({
            "viewerCount": 19,
            "totalLikes": 420,
            "events": [
                {"kind": "chat", "msgId": "1", "userId": "u1", "username": "Alice", "displayId": "alice1", "text": "keren bang"},
                {"kind": "gift", "msgId": "2", "userId": "u2", "username": "Bob", "displayId": "bob2", "giftId": "1", "giftName": "Rose", "count": 3, "diamonds": 3}
            ]
        });
        feed.ingest_im_events(&batch, "");
        tracker.record_im_events(&batch, "");
        tracker.record_telemetry(LiveTelemetrySample {
            send_bitrate_kbps: 5800.0,
            enc_fps: 60.0,
            total_drops: 0,
            delay_ms: 28,
            cpu_percent: 14.0,
            gpu_percent: 21.0,
            adapted: false,
        });
        tracker.finish_session(&feed, None, &tmp, true);

        ctx.begin_pass(egui::RawInput::default());
        tracker.show(&ctx, &tmp);
        let _ = ctx.end_pass();
        assert!(tracker.open);

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
