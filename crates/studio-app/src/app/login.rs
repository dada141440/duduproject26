use super::*;

pub(super) fn render_qr_texture(ctx: &egui::Context, content: &str) -> Option<TextureHandle> {
    let code = QrCode::new(content.as_bytes()).ok()?;
    let width = code.width();
    let quiet = 4usize;
    let scale = 6usize;
    let side = (width + quiet * 2) * scale;
    let mut pixels = vec![Color32::WHITE; side * side];

    for y in 0..width {
        for x in 0..width {
            if code[(x, y)] == qrcode::Color::Dark {
                for dy in 0..scale {
                    for dx in 0..scale {
                        let px = (x + quiet) * scale + dx;
                        let py = (y + quiet) * scale + dy;
                        pixels[py * side + px] = Color32::from_rgb(12, 14, 18);
                    }
                }
            }
        }
    }

    let img = ColorImage {
        size: [side, side],
        pixels,
    };
    Some(ctx.load_texture("tiktok_login_qr", img, TextureOptions::NEAREST))
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedQrPayload {
    token: String,
    client_secret: String,
    qr_url: String,
    qr_png_base64: String,
}

fn parse_qr_response_payload(res: &Value) -> Option<ParsedQrPayload> {
    let data = &res["data"];
    let token = data["token"].as_str().unwrap_or("").trim().to_string();
    let client_secret = data["clientSecret"].as_str().unwrap_or("").to_string();
    let qr_url = data["qrcode_index_url"].as_str().unwrap_or("").to_string();
    let qr_png_base64 = data["qrPngBase64"]
        .as_str()
        .or_else(|| data["qrcode"].as_str().filter(|s| !s.starts_with("http")))
        .unwrap_or("")
        .to_string();
    if token.is_empty() || (qr_url.is_empty() && qr_png_base64.is_empty()) {
        None
    } else {
        Some(ParsedQrPayload {
            token,
            client_secret,
            qr_url,
            qr_png_base64,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedAuthFields {
    logged_in: bool,
    uid: String,
    nickname: String,
    avatar_url: String,
}

fn parse_auth_status_fields(auth: &Value) -> ParsedAuthFields {
    let logged_in = auth["loggedIn"].as_bool().unwrap_or(false);
    if !logged_in {
        return ParsedAuthFields {
            logged_in: false,
            uid: String::new(),
            nickname: String::new(),
            avatar_url: String::new(),
        };
    }
    ParsedAuthFields {
        logged_in: true,
        uid: auth["uid"].as_str().unwrap_or("").trim().to_string(),
        nickname: auth["nickname"].as_str().unwrap_or("").trim().to_string(),
        avatar_url: auth["avatarUrl"].as_str().unwrap_or("").trim().to_string(),
    }
}

impl StudioLiteApp {
    pub(super) fn import_original_session(&mut self) {
        let own_pid = self.bridge.as_ref().map_or(0, |b| b.child_pid());
        let allowed = if own_pid > 0 { vec![own_pid] } else { vec![] };
        if let Err(e) = check_no_conflicting_tiktok_studio(&allowed) {
            self.error_banner = Some(e);
            return;
        }
        let Some(orig_dir) = default_original_tiktok_appdata() else {
            self.error_banner = Some("AppData folder not found.".into());
            return;
        };
        if let Some(old) = self.bridge.take() {
            old.shutdown();
        }
        let dst = self.userdata_dir();
        match copy_original_session_storage(&orig_dir, &dst) {
            Ok(_) => {
                self.error_banner = None;
                self.busy_label = Some("Importing session...".into());
                Self::spawn_bridge_boot(self.project_root.clone(), self.tx.clone());
            }
            Err(e) => {
                self.error_banner = Some(e);
                Self::spawn_bridge_boot(self.project_root.clone(), self.tx.clone());
            }
        }
    }

    pub(super) fn start_browser_login(&mut self) {
        let Some(client) = self.bridge.clone() else {
            return;
        };
        self.busy_label = Some("Signing in...".into());
        self.error_banner = None;
        let tx = self.tx.clone();
        thread::spawn(move || {
            match client.call("auth.openBrowserLogin", json!({}), Duration::from_secs(300)) {
                Ok(_) => {
                    let auth = client
                        .call("auth.getStatus", json!({}), Duration::from_secs(14))
                        .unwrap_or_else(|_| json!({"loggedIn": false}));
                    let _ = tx.send(WorkerMsg::AuthUpdated(auth));
                }
                Err(e) => {
                    let _ = tx.send(WorkerMsg::Error(format!("Sign-in failed: {e}")));
                }
            }
        });
    }

    pub(super) fn request_qr_login(&mut self) {
        let Some(client) = self.bridge.clone() else {
            return;
        };
        self.busy_label = Some("Loading QR...".into());
        self.error_banner = None;
        self.qr_scan_status = "loading".into();
        let tx = self.tx.clone();
        thread::spawn(move || {
            match client.call("auth.getQrCode", json!({}), Duration::from_secs(18)) {
                Ok(res) => match parse_qr_response_payload(&res) {
                    Some(parsed) => {
                        let _ = tx.send(WorkerMsg::QrReady {
                            qr_url: parsed.qr_url,
                            qr_png_base64: parsed.qr_png_base64,
                            token: parsed.token,
                            client_secret: parsed.client_secret,
                        });
                    }
                    None => {
                        let _ = tx.send(WorkerMsg::Error(
                            "QR code unavailable. Try Browser Login or Import Session.".into(),
                        ));
                    }
                },
                Err(e) => {
                    let _ = tx.send(WorkerMsg::Error(format!("QR request failed: {e}")));
                }
            }
        });
    }

    pub(super) fn poll_qr_if_needed(&mut self) {
        let Some(token) = self.qr_token.clone() else {
            return;
        };
        if self.last_qr_poll.elapsed() < Duration::from_millis(1600) {
            return;
        }
        if self.qr_poll_inflight.swap(true, Ordering::SeqCst) {
            return;
        }
        self.last_qr_poll = Instant::now();
        let Some(client) = self.bridge.clone() else {
            self.qr_poll_inflight.store(false, Ordering::SeqCst);
            return;
        };
        let secret = self.qr_client_secret.clone();
        let inflight = Arc::clone(&self.qr_poll_inflight);
        let tx = self.tx.clone();

        thread::spawn(move || {
            if let Ok(res) = client.call(
                "auth.checkQrConnect",
                json!({ "token": token, "clientSecret": secret }),
                Duration::from_secs(12),
            ) {
                let status = res["data"]["status"].as_str().unwrap_or("new").to_string();
                let auth = if status == "confirmed" {
                    if res["auth"].is_object() {
                        Some(res["auth"].clone())
                    } else {
                        client
                            .call("auth.getStatus", json!({}), Duration::from_secs(12))
                            .ok()
                    }
                } else {
                    None
                };
                let _ = tx.send(WorkerMsg::QrPollState { status, auth });
            }
            inflight.store(false, Ordering::SeqCst);
        });
    }

    pub(super) fn logout_account(&mut self) {
        let Some(client) = self.bridge.clone() else {
            self.error_banner = Some("Restart Studio Lite to complete sign out.".into());
            return;
        };
        self.busy_label = Some("Signing out...".into());
        self.error_banner = None;
        let tx = self.tx.clone();
        thread::spawn(move || {
            let msg = match client.call("auth.logout", json!({}), Duration::from_secs(15)) {
                Ok(auth) if auth["loggedIn"] == false => WorkerMsg::AuthUpdated(auth),
                Ok(_) => WorkerMsg::Error("Sign out was not confirmed. Please retry.".into()),
                Err(err) => WorkerMsg::Error(format!("Sign out failed: {err}")),
            };
            let _ = tx.send(msg);
        });
    }

    fn clear_account_cache(&mut self) {
        self.uid.clear();
        self.nickname.clear();
        self.host_avatar_url.clear();
        self.qr_token = None;
        self.qr_client_secret.clear();
        self.qr_scan_status.clear();
        self.qr_texture = None;
        self.show_boost_cards_modal = false;
        self.boost_cards.clear();
        self.boost_cards_fetched_session = false;
        self.clear_active_boost();
        self.live_feed.reset_for_new_room();
        self.host_notices.begin_room("");
        self.live_chat_draft.clear();
        self.live_chat_sending = false;
        self.avatar_pending.clear();
        self.avatar_failed.clear();
        self.avatar_lru.clear();
        self.avatar_textures.clear();
        self.avatar_raw_images.clear();
        self.alert_queue.clear();
        self.active_alert = None;
        self.last_alert_sound_at = None;
        self.alert_preview_texture = None;
        self.alert_last_rendered_key.clear();
        self.wish_session = WishSession::default();
        self.invalidate_visible_wishes();
    }

    pub(super) fn apply_auth_json(&mut self, auth: &Value) {
        let parsed = parse_auth_status_fields(auth);
        let account_changed = !parsed.uid.is_empty() && self.uid != parsed.uid;
        if self.logged_in && (!parsed.logged_in || account_changed) {
            self.clear_account_cache();
        }
        self.logged_in = parsed.logged_in;
        if parsed.logged_in {
            if !parsed.uid.is_empty() {
                self.uid = parsed.uid;
            }
            if !parsed.nickname.is_empty() {
                self.nickname = parsed.nickname;
            }
            if !parsed.avatar_url.is_empty() {
                self.host_avatar_url = parsed.avatar_url.clone();
                for item in &mut self.live_feed.items {
                    if item.kind == LiveFeedKind::HostChat && item.avatar_url.is_empty() {
                        item.avatar_url = parsed.avatar_url.clone();
                    }
                }
            }
        }
        if self.profile.last_nickname != self.nickname || self.profile.last_uid != self.uid {
            self.profile.last_nickname.clone_from(&self.nickname);
            self.profile.last_uid.clone_from(&self.uid);
            self.save_profile();
        }
    }

    pub(super) fn ui_modal_account_and_qr(&mut self, ctx: &egui::Context) {
        if !self.show_account_modal {
            return;
        }
        let mut open = self.show_account_modal;
        show_studio_modal(
            ctx,
            "obs_account_modal",
            "Account",
            None,
            390.0,
            &mut open,
            |ui, _inner_w| {
                if self.logged_in {
                    egui::Frame::new()
                        .fill(BG_STAGE)
                        .stroke(Stroke::new(1.0_f32, BORDER_DOCK))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::same(10))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                paint_status_pill(
                                    ui,
                                    STATE_EMERALD,
                                    Color32::from_rgb(17, 34, 28),
                                    Color32::from_rgb(26, 58, 46),
                                    STATE_EMERALD,
                                    "Connected",
                                );
                                ui.label(
                                    RichText::new(format_account_handle(&self.nickname, &self.uid))
                                        .color(TEXT_PRIMARY)
                                        .strong()
                                        .size(13.5),
                                );
                            });
                            if !self.uid.is_empty() {
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(format!("ID {}", self.uid))
                                        .color(TEXT_MUTED)
                                        .size(11.5),
                                );
                            }
                        });
                    ui.add_space(8.0);
                    if ui
                        .add_enabled(
                            !self.is_live
                                && self.busy_label.is_none()
                                && !self.qr_poll_inflight.load(Ordering::SeqCst)
                                && !self.game_tags_inflight.load(Ordering::SeqCst)
                                && !self.boost_cards_inflight.load(Ordering::SeqCst)
                                && !self.boost_consume_inflight.load(Ordering::SeqCst),
                            egui::Button::new("Sign Out"),
                        )
                        .clicked()
                    {
                        self.logout_account();
                    }
                } else {
                    let can_act = self.busy_label.is_none() && !self.is_live;

                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .add_enabled(
                                can_act && !self.is_recording,
                                egui::Button::new("Import Session"),
                            )
                            .clicked()
                        {
                            self.import_original_session();
                        }
                        if ui
                            .add_enabled(
                                can_act && self.bridge.is_some(),
                                egui::Button::new("Browser Login"),
                            )
                            .clicked()
                        {
                            self.start_browser_login();
                        }
                        let qr_btn_lbl = if self.qr_texture.is_some() {
                            "Reload QR"
                        } else {
                            "QR Code"
                        };
                        if ui
                            .add_enabled(
                                can_act && self.bridge.is_some(),
                                egui::Button::new(qr_btn_lbl),
                            )
                            .clicked()
                        {
                            self.request_qr_login();
                        }
                    });

                    if let Some(tex_id) = self.qr_texture.as_ref().map(TextureHandle::id) {
                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(6.0);
                        ui.vertical_centered(|ui| {
                            ui.image((tex_id, Vec2::new(200.0, 200.0)));
                            ui.add_space(6.0);
                            match self.qr_scan_status.as_str() {
                                "scanned" => {
                                    ui.label(
                                        RichText::new("Confirm on your phone")
                                            .color(STATE_EMERALD)
                                            .strong(),
                                    );
                                }
                                "expired" | "refuse" => {
                                    ui.label(
                                        RichText::new("Code expired").color(STATE_RED).strong(),
                                    );
                                }
                                _ => {
                                    ui.label(
                                        RichText::new("Scan with TikTok app").color(TEXT_SECONDARY),
                                    );
                                }
                            }
                        });
                    }
                }
            },
        );
        self.show_account_modal = open;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_qr_response_payload_handles_index_url_base64_fallback_and_rejects_incomplete() {
        let with_url = json!({
            "data": {
                "token": "tok_123",
                "clientSecret": "sec_abc",
                "qrcode_index_url": "https://www.tiktok.com/qr?token=tok_123",
                "qrcode": "https://ignored-when-http"
            }
        });
        let p = parse_qr_response_payload(&with_url).expect("valid qr url");
        assert_eq!(p.token, "tok_123");
        assert_eq!(p.client_secret, "sec_abc");
        assert_eq!(p.qr_url, "https://www.tiktok.com/qr?token=tok_123");
        assert!(p.qr_png_base64.is_empty());

        let with_b64 = json!({
            "data": {
                "token": "tok_456",
                "qrcode": "iVBORw0KGgoAAAANSUhEUg=="
            }
        });
        let p2 = parse_qr_response_payload(&with_b64).expect("valid qr base64 fallback");
        assert_eq!(p2.qr_png_base64, "iVBORw0KGgoAAAANSUhEUg==");

        assert!(parse_qr_response_payload(&json!({ "data": { "token": "" } })).is_none());
        assert!(
            parse_qr_response_payload(
                &json!({ "data": { "token": "t", "qrcode": "http://only-link" } })
            )
            .is_none()
        );
    }

    #[test]
    fn parse_auth_status_fields_trims_signed_in_and_clears_signed_out() {
        let signed_in = parse_auth_status_fields(&json!({
            "loggedIn": true,
            "uid": "  7012345  ",
            "nickname": "  hayzeed ",
            "avatarUrl": " https://p16-sign.tiktokcdn.com/a.jpg "
        }));
        assert!(signed_in.logged_in);
        assert_eq!(signed_in.uid, "7012345");
        assert_eq!(signed_in.nickname, "hayzeed");
        assert_eq!(signed_in.avatar_url, "https://p16-sign.tiktokcdn.com/a.jpg");

        let signed_out = parse_auth_status_fields(&json!({
            "loggedIn": false,
            "uid": "stale_uid",
            "nickname": "stale_name"
        }));
        assert!(!signed_out.logged_in);
        assert!(signed_out.uid.is_empty());
        assert!(signed_out.nickname.is_empty());
    }
}
