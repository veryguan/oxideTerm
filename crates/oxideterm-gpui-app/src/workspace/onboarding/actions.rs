use super::*;
use oxideterm_connections::{
    list_ssh_config_hosts, resolve_ssh_config_alias, saved_connection_from_ssh_host,
};

impl WorkspaceApp {
    pub(in crate::workspace) fn onboarding_disclaimer_locked(&self) -> bool {
        self.onboarding.open && !self.onboarding.disclaimer_accepted && !self.version_migration.open
    }

    pub(in crate::workspace) fn ensure_onboarding_tab(
        &mut self,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        let tab_id = if let Some(tab) = self
            .tabs(cx)
            .iter()
            .find(|tab| tab.kind == TabKind::Onboarding)
        {
            tab.id
        } else {
            let tab_id = self.alloc_tab_id(cx);
            self.insert_tab(
                Tab {
                    id: tab_id,
                    kind: TabKind::Onboarding,
                    title: self.i18n.t("onboarding.welcome"),
                    title_source: TabTitleSource::I18nKey("onboarding.welcome"),
                    root_pane: None,
                    active_pane_id: None,
                },
                cx,
            );
            tab_id
        };
        self.set_main_window_active_tab(Some(tab_id), cx);
        self.sync_active_tab_surface(cx);
        self.needs_active_pane_focus = false;
        if let Some(window) = window {
            self.reveal_active_tab(window, cx);
        }
    }

    fn remove_onboarding_tab(&mut self, cx: &mut Context<Self>) {
        while let Some(index) = self
            .tabs(cx)
            .iter()
            .position(|tab| tab.kind == TabKind::Onboarding)
        {
            let Some(transition) = self
                .tab_host
                .update(cx, |tab_host, _cx| tab_host.remove_tab_at(index))
            else {
                break;
            };
            self.finish_tab_removal(transition, None, None, cx);
        }
    }

    pub(in crate::workspace) fn open_onboarding_from_palette(
        &mut self,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        self.close_settings_select();
        self.blur_text_inputs(cx);
        self.finish_settings_slider_drag(cx);
        let disclaimer_accepted = self.onboarding.disclaimer_accepted
            || self
                .settings_store
                .settings()
                .onboarding_disclaimer_accepted
            || self.settings_store.settings().onboarding_completed;
        self.edit_settings(
            move |settings| {
                settings.onboarding_completed = false;
                // Persist the implied acceptance when migrating a completed legacy flow.
                settings.onboarding_disclaimer_accepted = disclaimer_accepted;
            },
            cx,
        );
        self.onboarding
            .reset_for_open(self.settings_store.settings());
        self.ensure_onboarding_tab(window, cx);
        self.notify_onboarding_view(cx);
        cx.notify();
    }

    pub(in crate::workspace) fn complete_onboarding(&mut self, cx: &mut Context<Self>) {
        if !self.onboarding.disclaimer_accepted {
            return;
        }
        let previous_settings = self.settings_store.settings().clone();
        let mut next_settings = previous_settings.clone();
        next_settings.onboarding_completed = true;
        next_settings.onboarding_disclaimer_accepted = true;
        if self.onboarding.ai_opt_in {
            next_settings.ai.enabled = true;
            next_settings.ai.enabled_confirmed = true;
            if self.onboarding.tool_use_opt_in {
                next_settings.ai.tool_use.enabled = true;
            }
        }
        // Publish completion and runtime opt-ins only after the durable file swap succeeds.
        match self.settings_store.replace_and_save(next_settings) {
            Ok(saved) => {
                self.apply_loaded_settings_to_runtime(&previous_settings, &saved.settings, cx);
                self.settings_workspace.update(cx, |settings, _cx| {
                    settings.acknowledge_external_store_state()
                });
                self.emit_native_plugin_settings_events(&previous_settings, &saved.settings, cx);
                self.sync_tab_titles(cx);
                self.onboarding.save_failed = false;
                self.onboarding.open = false;
                self.remove_onboarding_tab(cx);
                self.close_settings_select();
                self.blur_text_inputs(cx);
                self.finish_settings_slider_drag(cx);
            }
            Err(_) => {
                // Settings errors may contain file content; expose only a localized save failure.
                self.onboarding.save_failed = true;
            }
        }
        gpui::App::notify(cx, self.onboarding_view.entity_id());
        cx.notify();
    }

    pub(in crate::workspace) fn toggle_onboarding_disclaimer_acceptance(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let accepted = !self.onboarding.disclaimer_accepted;
        self.onboarding.disclaimer_accepted = accepted;
        self.edit_settings(
            move |settings| settings.onboarding_disclaimer_accepted = accepted,
            cx,
        );
    }

    pub(in crate::workspace) fn onboarding_go_to_step(
        &mut self,
        step: usize,
        cx: &mut Context<Self>,
    ) {
        if step >= ONBOARDING_TOTAL_STEPS
            || (!self.onboarding.disclaimer_accepted && step > OnboardingStep::DISCLAIMER_INDEX)
        {
            return;
        }
        if step == self.onboarding.step {
            return;
        }
        self.onboarding.step = step;
        self.close_settings_select();
        self.blur_text_inputs(cx);
        self.finish_settings_slider_drag(cx);
        if OnboardingStep::from_index(step) == OnboardingStep::Launch {
            if self
                .settings_workspace
                .read(cx)
                .cli_companion_needs_refresh()
            {
                self.refresh_cli_companion_status(cx);
            }
            if self.onboarding.host_count.is_none() {
                self.refresh_onboarding_ssh_host_count(cx);
            }
        }
        self.notify_onboarding_view(cx);
    }

    pub(in crate::workspace) fn onboarding_next(&mut self, cx: &mut Context<Self>) {
        if !self.onboarding.disclaimer_accepted
            && self.onboarding.step >= OnboardingStep::DISCLAIMER_INDEX
        {
            return;
        }
        if self.onboarding.step + 1 < ONBOARDING_TOTAL_STEPS {
            self.onboarding_go_to_step(self.onboarding.step + 1, cx);
        } else {
            self.complete_onboarding(cx);
        }
    }

    pub(in crate::workspace) fn onboarding_back(&mut self, cx: &mut Context<Self>) {
        if self.onboarding.step > 0 {
            self.onboarding_go_to_step(self.onboarding.step - 1, cx);
        }
    }

    pub(in crate::workspace) fn onboarding_skip_to_quick_start(&mut self, cx: &mut Context<Self>) {
        if self.onboarding.disclaimer_accepted {
            self.onboarding_go_to_step(ONBOARDING_TOTAL_STEPS - 1, cx);
        }
    }

    pub(in crate::workspace) fn close_onboarding_if_allowed(&mut self, cx: &mut Context<Self>) {
        if self.onboarding.disclaimer_accepted {
            self.complete_onboarding(cx);
        }
    }

    pub(in crate::workspace) fn handle_onboarding_key(
        &mut self,
        event: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.onboarding.open {
            return false;
        }
        if self.open_settings_select.is_some() {
            if !self.handle_appearance_theme_select_key(event, cx)
                && event.keystroke.key == "escape"
            {
                self.close_settings_select();
                self.notify_onboarding_view(cx);
                cx.notify();
            }
            return true;
        }
        if self.focused_settings_input.is_some()
            || self
                .settings_workspace
                .read(cx)
                .settings_entity_focused_input()
                .is_some()
        {
            self.handle_settings_input_key(event, cx);
            return true;
        }
        match event.keystroke.key.as_str() {
            "escape" => self.close_onboarding_if_allowed(cx),
            "enter" => self.onboarding_next(cx),
            "left" | "arrowleft" => self.onboarding_back(cx),
            "right" | "arrowright" => self.onboarding_next(cx),
            _ => return false,
        }
        true
    }

    pub(in crate::workspace) fn refresh_onboarding_ssh_host_count(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let runtime = self.forwarding_runtime.clone();
        cx.spawn(async move |weak, cx| {
            let count = runtime
                .spawn_blocking(|| {
                    list_ssh_config_hosts(&HashSet::new())
                        .map(|hosts| hosts.into_iter().filter(|host| host.alias != "*").count())
                })
                .await
                .map_err(|error| error.to_string())
                .and_then(|result| result.map_err(|error| error.to_string()))
                .unwrap_or(0);
            let _ = weak.update(cx, |this, cx| {
                this.onboarding.host_count = Some(count);
                this.notify_onboarding_view(cx);
            });
        })
        .detach();
    }

    pub(in crate::workspace) fn import_onboarding_ssh_hosts(&mut self, cx: &mut Context<Self>) {
        if self.onboarding.import_state != OnboardingImportState::Idle {
            return;
        }
        self.onboarding.import_state = OnboardingImportState::Loading;
        let existing_names = self
            .connection_store
            .connections()
            .iter()
            .map(|connection| connection.name.clone())
            .collect::<HashSet<_>>();
        let aliases = list_ssh_config_hosts(&existing_names)
            .map(|hosts| {
                hosts
                    .into_iter()
                    .filter(|host| host.alias != "*")
                    .map(|host| host.alias)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let mut imported = 0usize;
        for alias in aliases {
            if self
                .connection_store
                .connections()
                .iter()
                .any(|connection| connection.name == alias)
            {
                continue;
            }
            let Ok(Some(host)) = resolve_ssh_config_alias(&alias) else {
                continue;
            };
            let Ok(connection) = saved_connection_from_ssh_host(host) else {
                continue;
            };
            if self
                .connection_store
                .import_ssh_connection(connection)
                .is_ok()
            {
                imported += 1;
            }
        }
        let _ = self.connection_store.save();
        self.settings_workspace.update(cx, |settings, _cx| {
            settings.acknowledge_external_store_state()
        });
        self.onboarding.imported_count = imported;
        self.onboarding.import_state = OnboardingImportState::Done;
        self.onboarding.host_count = Some(imported);
        self.notify_onboarding_view(cx);
    }

    pub(in crate::workspace) fn onboarding_open_terminal(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.complete_onboarding(cx);
        let _ = self.create_local_terminal_tab(window, cx);
    }

    pub(in crate::workspace) fn onboarding_open_new_connection(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.complete_onboarding(cx);
        self.open_new_connection_form(window, cx);
    }

    pub(in crate::workspace) fn onboarding_open_connection_importers(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.complete_onboarding(cx);
        self.open_connection_importers_settings(window, cx);
    }

    pub(in crate::workspace) fn onboarding_open_cli_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.complete_onboarding(cx);
        self.settings_workspace.update(cx, |settings, cx| {
            settings.set_active_tab(SettingsTab::General, cx)
        });
        self.open_settings(window, cx);
    }
}
