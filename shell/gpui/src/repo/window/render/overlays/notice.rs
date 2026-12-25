use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, deferred, div, px, rgb,
};

use crate::app::theme::{Theme, ui_size};
use crate::repo::window::RepoWindow;
use crate::ui::icons::glyph;
use crate::ui::overlay::{overlay_card, overlay_header, overlay_layer};
use crate::ui::primitives::{button, small_button};

pub(crate) fn error_overlay(
    message: gpui::SharedString,
    t: &Theme,
    cx: &mut Context<RepoWindow>,
) -> AnyElement {
    overlay_layer()
        .child(
            overlay_card(t, 460.)
                .child(overlay_header(
                    glyph::WARNING,
                    t.error_fg,
                    jayjay_i18n::repo::operation_failed(),
                    "",
                    t,
                ))
                .child(
                    div()
                        .text_size(ui_size(12.))
                        .line_height(ui_size(18.))
                        .text_color(rgb(t.fg_dim))
                        .child(message),
                )
                .child(
                    div().flex().flex_row().justify_end().child(
                        button("error-ok", jayjay_i18n::repo::ok(), t, true)
                            .debug_selector(|| "error-ok".to_owned())
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.vm.update(cx, |vm, cx| {
                                    vm.clear_error();
                                    cx.notify();
                                });
                            })),
                    ),
                ),
        )
        .into_any_element()
}

impl RepoWindow {
    /// Takes no height; place it after the content whose bottom trailing corner it covers and before any bars it must stay clear of.
    pub(crate) fn toast_overlay(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let toast = self.feedback.toast.clone()?;
        let mut card = div()
            .debug_selector(|| "toast".to_owned())
            // Keeps a click on Undo from also reaching the pane beneath it.
            .occlude()
            .flex()
            .flex_row()
            .items_center()
            .gap(ui_size(12.))
            .max_w(ui_size(520.))
            .px(ui_size(18.))
            .py(ui_size(10.))
            .rounded(ui_size(14.))
            .border_1()
            .border_color(rgb(t.border))
            .bg(rgb(t.header_bg))
            .text_size(ui_size(13.))
            .line_height(ui_size(18.))
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(rgb(t.fg))
            .child(div().min_w_0().child(toast.message));
        if let Some(operation_id) = toast.undo_operation_id {
            card = card.child(
                small_button("toast-undo", jayjay_i18n::repo::undo(), t)
                    .debug_selector(|| "toast-undo".to_owned())
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.undo_toast_operation(operation_id.clone(), cx);
                    })),
            );
        }
        let corner = div()
            .absolute()
            .bottom_0()
            .left_0()
            .right_0()
            .flex()
            .justify_end()
            .p(ui_size(16.))
            // Deferred so it stays above the sheets and editors drawn after it.
            .child(deferred(card));
        Some(
            div()
                .relative()
                .flex_none()
                .w_full()
                .h(px(0.))
                .child(corner)
                .into_any_element(),
        )
    }
}
