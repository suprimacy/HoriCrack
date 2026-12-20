//! Settings' Account card in the glass look, as the mockup's: who plays now (a big head, the
//! name, how), and the Microsoft card beside it with its white Sign in with Microsoft button.
//!
//! Not in the mockup, kept in its patterns: the Microsoft accounts already signed in (in the
//! Microsoft card, with Play as, Refresh and Sign out), the sign-in's code, progress and problems.

use super::*;
use crate::glass_ui::{self as ui, white, Tone};
use crate::servers_page::Field;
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
        chips.child(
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
        )
    }
}
