use super::*;

struct Notice {
    id: String,
    title: String,
    body: String,
}

#[derive(Default)]
pub(super) struct HostNotices {
    // A final ControlMessage may arrive in the same frame as LiveDropped.
    room: String,
    dialogs: VecDeque<Notice>,
    toast: Option<(String, Instant)>,
}

impl HostNotices {
    pub(super) fn begin_room(&mut self, room: &str) {
        self.room.clear();
        self.room.push_str(room);
        self.dialogs.clear();
        self.toast = None;
    }

    pub(super) fn receive(&mut self, data: &Value) {
        if self.room.is_empty() || data["roomId"].as_str() != Some(&self.room) {
            return;
        }
        let field = |key: &str| data[key].as_str().unwrap_or("").trim();
        let id = field("punishId");
        if data["retract"] == true {
            if !id.is_empty() {
                self.dialogs.retain(|n| n.id != id);
            }
            return;
        }
        let (title, body, toast) = (field("title"), field("body"), field("toast"));
        if !title.is_empty() || !body.is_empty() {
            self.dialogs.push_back(Notice {
                id: id.into(),
                title: title.into(),
                body: body.into(),
            });
        }
        if !toast.is_empty() {
            self.toast = Some((toast.into(), Instant::now()));
        }
    }

    pub(super) fn is_open(&self) -> bool {
        !self.dialogs.is_empty()
    }

    pub(super) fn show_message(&mut self, message: &str) {
        self.toast = Some((message.to_owned(), Instant::now()));
    }

    pub(super) fn dismiss(&mut self) -> bool {
        self.dialogs.pop_front().is_some()
    }

    pub(super) fn show(&mut self, ctx: &egui::Context) {
        if let Some((toast, since)) = &self.toast {
            // TikTok LIVE Studio 1.41.2: creator-ui module 489235, ToastV3 default.
            let remaining = Duration::from_secs(3).saturating_sub(since.elapsed());
            if remaining.is_zero() {
                self.toast = None;
            } else {
                ctx.request_repaint_after(remaining);
                egui::Area::new(Id::new("host_notice_toast"))
                    .anchor(egui::Align2::CENTER_TOP, [0.0, 42.0])
                    .order(egui::Order::Foreground)
                    .show(ctx, |ui| {
                        egui::Frame::popup(ui.style())
                            .fill(BG_SURFACE)
                            .inner_margin(12)
                            .show(ui, |ui| {
                                ui.set_max_width(460.0);
                                ui.label(RichText::new("TikTok LIVE").strong());
                                ui.label(toast);
                            });
                    });
            }
        }
        let Some(notice) = self.dialogs.front() else {
            return;
        };
        let mut open = true;
        let mut dismiss = false;
        show_studio_modal(
            ctx,
            "host_notice",
            "TikTok LIVE",
            Some(ObsIcon::AlertBox),
            460.0,
            &mut open,
            |ui, width| {
                egui::ScrollArea::vertical()
                    .max_height(240.0)
                    .show(ui, |ui| {
                        if !notice.title.is_empty() {
                            ui.label(
                                RichText::new(&notice.title)
                                    .strong()
                                    .size(16.0)
                                    .color(TEXT_PRIMARY),
                            );
                        }
                        if !notice.body.is_empty() {
                            ui.label(RichText::new(&notice.body).color(TEXT_PRIMARY));
                        }
                    });
                modal_footer_sep(ui, width);
                dismiss = modal_primary_button(ui, "OK", true).clicked();
            },
        );
        if !open || dismiss {
            self.dismiss();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_notice_is_room_scoped_and_only_retracts_the_matching_dialog() {
        let mut notices = HostNotices::default();
        let msg =
            json!({"roomId":"42", "punishId":"a", "title":"A", "body":"Body", "toast":"Short"});
        notices.begin_room("43");
        notices.receive(&msg);
        assert!(!notices.is_open() && notices.toast.is_none());
        notices.begin_room("42");
        notices.receive(&msg);
        notices.receive(&json!({"roomId":"42", "punishId":"b", "title":"B"}));
        assert_eq!(notices.dialogs.front().unwrap().title, "A");
        notices.receive(&json!({"roomId":"42", "punishId":"a", "retract":true}));
        assert_eq!(notices.toast.as_ref().unwrap().0, "Short");
        assert_eq!(notices.dialogs.front().unwrap().title, "B");
        assert!(notices.dismiss());
        assert!(!notices.is_open());
        notices.receive(&msg);
        notices.begin_room("44");
        assert!(!notices.is_open() && notices.toast.is_none());
    }
}
