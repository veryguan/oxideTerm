use gpui::{Context, PathPromptOptions, SharedString};

use super::{PortableStatusRefresh, WorkspaceApp};
use crate::workspace::{TerminalNotice, TerminalNoticeVariant};

impl WorkspaceApp {
    pub(in crate::workspace::settings) fn handle_portable_settings_action(
        &mut self,
        request: oxideterm_gpui_settings_view::portable_runtime::PortableSettingsRequest,
        cx: &mut Context<Self>,
    ) {
        use oxideterm_gpui_settings_view::portable_runtime::PortableSettingsRequest::*;
        match request {
            ToggleAutoUnlock(enabled) => self.set_portable_auto_unlock_enabled(enabled, cx),
            ChangePassword => self.open_portable_password_change_dialog(cx),
            SelectDirectory => self.select_portable_data_directory(cx),
            ResetDirectory => self.reset_portable_data_directory(cx),
        }
    }

    fn select_portable_data_directory(&mut self, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(SharedString::from(
                self.i18n.t("settings_view.general.select_data_directory"),
            )),
        });
        cx.spawn(async move |weak, cx| {
            let selected = match receiver.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next(),
                _ => None,
            };
            let Some(path) = selected else {
                return;
            };
            let _ = weak.update(cx, |this, cx| {
                this.apply_portable_data_directory_override(Some(path), cx);
            });
        })
        .detach();
    }

    fn reset_portable_data_directory(&mut self, cx: &mut Context<Self>) {
        self.apply_portable_data_directory_override(None, cx);
    }

    fn apply_portable_data_directory_override(
        &mut self,
        directory: Option<std::path::PathBuf>,
        cx: &mut Context<Self>,
    ) {
        let result =
            oxideterm_portable_runtime::update_portable_data_dir_config(directory.as_deref());
        match result {
            Ok(_) => {
                self.push_workspace_notice(
                    TerminalNotice {
                        title: self
                            .i18n
                            .t("settings_view.general.data_directory_restart_notice"),
                        description: directory.map(|path| path.display().to_string()),
                        status_text: None,
                        progress: None,
                        variant: TerminalNoticeVariant::Success,
                    },
                    cx,
                );
                self.refresh_portable_settings_snapshot(true, cx);
            }
            Err(error) => {
                self.push_workspace_notice(
                    TerminalNotice {
                        title: self
                            .i18n
                            .t("settings_view.general.portable_status_unavailable"),
                        description: Some(error.to_string()),
                        status_text: None,
                        progress: None,
                        variant: TerminalNoticeVariant::Error,
                    },
                    cx,
                );
            }
        }
        cx.notify();
    }

    pub(in crate::workspace) fn ensure_portable_settings_snapshot(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.refresh_portable_settings_snapshot(false, cx);
    }

    pub(in crate::workspace) fn refresh_portable_settings_snapshot(
        &mut self,
        force: bool,
        cx: &mut Context<Self>,
    ) {
        let runtime = self.forwarding_runtime.clone();
        self.settings_workspace.update(cx, |settings, cx| {
            settings.start_portable_status_refresh(
                force,
                runtime,
                move || {
                    let status = oxideterm_portable_runtime::portable_status_snapshot()
                        .map_err(|error| error.to_string());
                    PortableStatusRefresh {
                        status,
                        exportable_secret_count: 0,
                    }
                },
                cx,
            );
        });
    }

    pub(in crate::workspace) fn open_portable_password_change_dialog(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.ime_marked_text = None;
        self.clear_ime_selection();
        self.settings_workspace.update(cx, |settings, cx| {
            settings.open_portable_password_dialog(cx)
        });
    }

    pub(in crate::workspace) fn close_portable_password_change_dialog(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.ime_marked_text = None;
        self.clear_ime_selection();
        let delay = oxideterm_gpui_ui::motion::duration(
            &self.tokens,
            oxideterm_gpui_ui::motion::MotionDuration::Overlay,
        );
        self.settings_workspace.update(cx, |settings, cx| {
            settings.close_portable_password_dialog(delay, cx);
        });
    }

    pub(in crate::workspace) fn submit_portable_password_change(&mut self, cx: &mut Context<Self>) {
        let runtime = self.forwarding_runtime.clone();
        let dialog_exit_delay = oxideterm_gpui_ui::motion::duration(
            &self.tokens,
            oxideterm_gpui_ui::motion::MotionDuration::Overlay,
        );
        let too_short_error = self
            .i18n
            .t("settings_view.general.portable_password_too_short");
        let mismatch_error = self
            .i18n
            .t("settings_view.general.portable_password_mismatch");
        self.settings_workspace.update(cx, |settings, cx| {
            settings.submit_portable_password_change(
                runtime,
                dialog_exit_delay,
                too_short_error,
                mismatch_error,
                cx,
            );
        });
    }

    pub(in crate::workspace) fn set_portable_auto_unlock_enabled(
        &mut self,
        enabled: bool,
        cx: &mut Context<Self>,
    ) {
        let runtime = self.forwarding_runtime.clone();
        let action_error = self
            .i18n
            .t("settings_view.general.portable_auto_unlock_action_failed");
        self.settings_workspace.update(cx, |settings, cx| {
            settings.set_portable_auto_unlock_enabled(runtime, enabled, action_error, cx);
        });
    }
}
