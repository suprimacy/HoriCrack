//! Settings' Account card in the glass look, as the mockup's: who plays now (a big head, the
//! name, how), and the Microsoft card beside it with its white Sign in with Microsoft button.
//!
//! Not in the mockup, kept in its patterns: the Microsoft accounts already signed in (in the
//! Microsoft card, with Play as, Refresh and Sign out), the sign-in's code, progress and problems.

use super::*;
use crate::glass_ui::{self as ui, white, Tone};
use crate::servers_page::Field;
use gpui::img;
use horizon_theme::glass::{ink, radius};

impl Launcher {
    pub(super) fn glass_account(&mut self, cx: &mut Context<Self>) -> Div {
        self.glass_who_plays(cx).w_full().min_w_0().p(px(20.))
    }

    /// The player now.
    fn glass_who_plays(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let (uuid, name, status) = match self.accounts.player() {
            account::Player::Microsoft(uuid) => (
                Some(uuid),
                self.accounts
                    .selected()
                    .map_or_else(String::new, |a| a.name.clone()),
                (Tone::Live, tr("Microsoft account · online servers too")),
            ),
            account::Player::Offline(name) => (
                None,
                name,
                (Tone::Off, tr("Offline · single player and LAN worlds")),
            ),
            account::Player::GameName => (
                None,
                "Player".to_string(),
                (Tone::Off, tr("Offline · single player and LAN worlds")),
            ),
        };
        let head = div()
            .flex_none()
            .size(px(56.))
            .rounded(px(14.))
            .overflow_hidden()
            .child(
                self.profile_heads
                    .draw(uuid.as_deref(), 56., self.scale, &t),
            );
        let header = div().flex().items_center().gap(px(16.)).child(head).child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .gap(px(10.))
                .child(
                    div()
                        .font_family(horizon_theme::glass::DISPLAY_FONT)
                        .font_weight(FontWeight::SEMIBOLD)
                        // A compact summary: the top bar and the account rows name the
                        // player too, so this is no page headline.
                        .text_size(px(22.))
                        .line_height(px(28.))
                        .text_color(white(ink::FULL))
                        .truncate()
                        .child(name),
                )
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(8.))
                        .child(ui::dot(status.0).mt(px(7.)))
                        .child(
                            ui::text(14., FontWeight::NORMAL, 0.65)
                                .flex_1()
                                .min_w_0()
                                .line_height(px(21.))
                                .child(status.1),
                        ),
                ),
        );

        div()
            .flex()
            .flex_col()
            .child(header)
            .child(
                ui::text(13., FontWeight::MEDIUM, 0.6)
                    .mt(px(20.))
                    .child(tr("Offline names")),
            )
            .child(self.glass_offline_names(cx))
            .child(
                ui::text(12., FontWeight::NORMAL, 0.45)
                    .mt(px(10.))
                    .line_height(px(18.))
                    .child(tr(
                        "An offline name plays without an account: single player and LAN \
                         worlds, and servers that take any name. Online servers need a Microsoft \
                         account that owns Minecraft.",
                    )),
            )
    }

    /// The offline names: a chip each that plays as it, an × that forgets it, and the field
    /// that adds one.
    fn glass_offline_names(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let now = self.accounts.player();
        let mut chips = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .mt(px(10.));
        for (i, name) in self.accounts.offline.clone().into_iter().enumerate() {
            let plays = now == account::Player::Offline(name.clone());
            let (who, forget) = (name.clone(), name.clone());
            chips = chips.child(
                div()
                    .id(SharedString::from(format!("offline-chip-{i}")))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .h(px(32.))
                    .px(px(12.))
                    .rounded(px(radius::CONTROL))
                    .bg(white(if plays { 0.12 } else { 0.05 }))
                    .cursor_pointer()
                    .hover(move |s| s.bg(white(0.09)))
                    .child(
                        ui::text(13., FontWeight::MEDIUM, if plays { 0.95 } else { 0.7 })
                            .child(name),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.play_as(account::Player::Offline(who.clone()));
                        cx.notify();
                    }))
                    .child(
                        div()
                            .id(SharedString::from(format!("offline-forget-{i}")))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                cx.stop_propagation();
                                this.forget_offline(&forget);
                                cx.notify();
                            }))
                            .child(ui::icon("cancel-01", 12., white(0.5))),
                    ),
            );
        }
        let panel = chips.child(
            div()
                .flex()
                .items_center()
                .h(px(40.))
                .pr(px(4.))
                .rounded(px(radius::CONTROL))
                .bg(white(0.05))
                .child(self.field(Field::OfflineName, tr("Add a name"), 150., cx))
                .child(
                    ui::quiet("offline-add", tr("Add"), 30., &t)
                        .px(px(10.))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.offline_name_enter();
                            cx.notify();
                        })),
                ),
        );
        panel
    }

    /// The look of the offline name that plays: preview, skin and cape pickers, arm model.
    pub(super) fn look_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let account::Player::Offline(name) = self.accounts.player() else {
            return div().child(
                ui::text(13., FontWeight::NORMAL, 0.6)
                    .child(tr("Add an offline name to dress it.")),
            );
        };
        let look = self.accounts.look(&name);
        let (skin_file, cape_file) =
            horizon_launcher::skins::files(&horizon_launcher::skins::dir(), &name);
        let (skin, cape) = (skin_file.is_file(), cape_file.is_file());
        let (pick_skin, pick_cape, model_of, forgot) =
            (name.clone(), name.clone(), name.clone(), name.clone());
        let (dl_skin, dl_cape) = (name.clone(), name.clone());
        let controls = div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(440.))
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        ui::quiet("look-skin", tr("Skin…"), 32., &t).on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                this.choose_look(pick_skin.clone(), false, cx)
                            },
                        )),
                    )
                    .child(
                        ui::quiet("look-cape", tr("Cape…"), 32., &t).on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                this.choose_look(pick_cape.clone(), true, cx)
                            },
                        )),
                    )
                    .child(
                        ui::quiet(
                            "look-model",
                            match look.model {
                                horizon_launcher::skins::Model::Slim => tr("Slim arms"),
                                horizon_launcher::skins::Model::Classic => tr("Classic arms"),
                            },
                            32.,
                            &t,
                        )
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| this.flip_look_model(&model_of, cx),
                        )),
                    )
                    .when(skin || cape, |d| {
                        d.child(
                            ui::quiet("look-forget", tr("Forget look"), 32., &t).on_click(
                                cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    this.forget_look(&forgot, cx)
                                }),
                            ),
                        )
                    })
                    .child(
                        ui::text(12., FontWeight::NORMAL, 0.5).child(match (skin, cape) {
                            (true, true) => tr("Skin and cape set."),
                            (true, false) => tr("Skin set."),
                            (false, true) => tr("Cape set."),
                            (false, false) => tr("No skin or cape yet."),
                        }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(self.field(Field::SkinUrl, tr("Paste a skin or cape link"), 240., cx))
                    .child(
                        ui::quiet("look-dl-skin", tr("Download skin"), 30., &t).on_click(
                            cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.download_look(dl_skin.clone(), false, cx)
                            }),
                        ),
                    )
                    .child(
                        ui::quiet("look-dl-cape", tr("Download cape"), 30., &t).on_click(
                            cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.download_look(dl_cape.clone(), true, cx)
                            }),
                        ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(self.field(Field::SkinName, tr("A Minecraft player's name"), 240., cx))
                    .child(ui::quiet("look-find", tr("Find skin"), 30., &t).on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.look_up_player(cx)),
                    )),
            )
            .children(self.look_note.clone().map(|note| {
                ui::text(12., FontWeight::NORMAL, 0.5)
                    .text_color(t.danger)
                    .child(note)
            }));
        // The 3D view in its box: drag it with the mouse button held to turn it.
        let cape_png = std::fs::read(&cape_file)
            .ok()
            .and_then(|bytes| horizon_launcher::skins::read_cape(&bytes).ok());
        let preview = std::fs::read(&skin_file)
            .ok()
            .and_then(|bytes| horizon_launcher::skins::read_skin(&bytes).ok())
            .map(|png| {
                let (texels, w, h) = horizon_launcher::skins::turn(
                    &png,
                    cape_png.as_ref(),
                    look.model,
                    self.look_angle,
                    self.look_pitch,
                );
                (
                    art::bake(&texels, w as usize, h as usize, 1., self.scale),
                    w,
                    h,
                )
            });
        // Dragging turns the view left/right and up/down, past the box's edge.
        let this = cx.entity().downgrade();
        window.on_mouse_event({
            let this = this.clone();
            move |ev: &gpui::MouseMoveEvent, phase, _, cx| {
                if !phase.capture() {
                    return;
                }
                let _ = this.update(cx, |this, cx| {
                    let Some(last) = this.look_cursor else {
                        return;
                    };
                    if ev.pressed_button != Some(gpui::MouseButton::Left) {
                        this.look_cursor = None;
                        cx.notify();
                        return;
                    }
                    let (x, y) = (f32::from(ev.position.x), f32::from(ev.position.y));
                    this.look_angle += (x - last.0) * 0.035;
                    this.look_pitch = (this.look_pitch + (y - last.1) * 0.025).clamp(-1.25, 1.25);
                    this.look_cursor = Some((x, y));
                    cx.notify();
                });
            }
        });
        window.on_mouse_event(move |ev: &gpui::MouseUpEvent, phase, _, cx| {
            if !phase.capture() || ev.button != gpui::MouseButton::Left {
                return;
            }
            let _ = this.update(cx, |this, cx| {
                if this.look_cursor.take().is_some() {
                    cx.notify();
                }
            });
        });
        let mut view = div()
            .id("look-turn")
            .flex_none()
            .w(px(220.))
            .h(px(280.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius::PANEL))
            .border_1()
            .border_color(white(0.15))
            .when(self.look_cursor.is_some(), |d| d.cursor_grabbing())
            .when(self.look_cursor.is_none(), |d| d.cursor_pointer())
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                    this.look_cursor =
                        Some((f32::from(event.position.x), f32::from(event.position.y)));
                    cx.notify();
                }),
            );
        if let Some((preview, w, h)) = preview {
            view = view.child(img(preview).w(px(w as f32)).h(px(h as f32)));
        }
        div()
            .flex()
            .gap(px(16.))
            .items_start()
            .child(controls)
            .child(view)
    }
}
