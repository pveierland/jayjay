use crate::app::config::{self, AppConfig, ScreenAfterLastClose};
use gpui::{AnyElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div};
use jayjay_i18n::{repo, settings};

use super::search::SettingsItem;
use super::shared::toggle_field;
use crate::app::theme::{Theme, ui_size};
use crate::ui::form::{field_row, form_footer, form_section};
use crate::ui::icons::glyph;
use crate::ui::segmented::{segment, segmented};

pub(super) fn workflow_section(cfg: &AppConfig, t: &Theme) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(ui_size(24.))
        .child(form_section(
            settings::confirmations(),
            [
                toggle_field(
                    glyph::TRASH,
                    SettingsItem::ConfirmAbandon.label(t),
                    !cfg.features.skip_abandon_confirmation,
                    |c| c.features.skip_abandon_confirmation ^= true,
                    "workflow-confirm-abandon",
                    t,
                ),
                toggle_field(
                    glyph::FOLDER_MINUS,
                    SettingsItem::ConfirmWorkspaceDelete.label(t),
                    !cfg.features.skip_workspace_delete_confirmation,
                    |c| c.features.skip_workspace_delete_confirmation ^= true,
                    "workflow-confirm-workspace-delete",
                    t,
                ),
                toggle_field(
                    glyph::APP_WINDOW,
                    SettingsItem::ConfirmDragRebase.label(t),
                    cfg.features.confirm_drag_rebase,
                    |c| c.features.confirm_drag_rebase ^= true,
                    "workflow-confirm-rebase",
                    t,
                ),
            ],
            t,
        ))
        .child(
            form_section(
                settings::repository_windows(),
                [
                    field_row(
                        glyph::LIST,
                        SettingsItem::ScreenAfterLastClose.label(t),
                        screen_after_last_close_segmented(cfg.layout.screen_after_last_close, t),
                        t,
                    ),
                    toggle_field(
                        glyph::COLUMNS,
                        SettingsItem::RepoTabs.label(t),
                        cfg.layout.repo_tabs,
                        |c| c.layout.repo_tabs ^= true,
                        "workflow-repo-tabs",
                        t,
                    ),
                ],
                t,
            )
            .child(form_footer(settings::repo_tabs_detail(), t)),
        )
        .child(
            form_section(
                settings::remotes(),
                [toggle_field(
                    glyph::CLOUD,
                    SettingsItem::CheckRemoteUpdates.label(t),
                    cfg.features.check_remote_updates,
                    |c| c.features.check_remote_updates ^= true,
                    "workflow-check-remote-updates",
                    t,
                )],
                t,
            )
            .child(form_footer(settings::check_remote_updates_detail(), t)),
        )
        .into_any_element()
}

fn screen_after_last_close_segmented(current: ScreenAfterLastClose, t: &Theme) -> AnyElement {
    let segments = [
        (
            ScreenAfterLastClose::RepositoryList,
            repo::repository_list(),
            "after-last-close-repository-list",
        ),
        (
            ScreenAfterLastClose::Nothing,
            settings::screen_after_last_close_nothing(),
            "after-last-close-nothing",
        ),
    ]
    .map(|(screen, label, id)| {
        segment(id, label, screen == current, t).on_click(move |_, _, cx| {
            config::update(cx, move |c| c.layout.screen_after_last_close = screen)
        })
    });
    segmented(segments, t).into_any_element()
}
