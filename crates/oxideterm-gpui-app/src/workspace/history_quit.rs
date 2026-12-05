use super::*;

/// Explicit exit path deferred to release any active entity update lease before quitting.
pub(crate) fn request_app_quit(cx: &mut App) {
    cx.defer(|cx| {
        oxideterm_desktop_presence::request_quit();
        cx.quit();
    });
}

impl WorkspaceApp {
    /// Keeps explicit quit intents behind the same confirmation used for terminal closes.
    pub(crate) fn request_application_quit(&mut self, cx: &mut Context<Self>) {
        if self.tab_host.read(cx).close_confirm() != Some(&TabCloseConfirm::ApplicationQuit) {
            self.skip_future_ssh_close_confirmations = false;
            self.tab_host.update(cx, |host, cx| {
                host.open_close_confirm(TabCloseConfirm::ApplicationQuit, cx);
            });
        }
        // The close dialog is mounted by the main shell, including for tray and detached-window quits.
        oxideterm_desktop_presence::show_main_window();
        if let Some(handle) = self
            .window_registry
            .handle_for_role(window_registry::WindowRole::Main)
        {
            let _ = handle.update(cx, |_root, window, _cx| window.activate_window());
        }
        cx.notify();
    }

    /// Completes an approved application exit.
    pub(in crate::workspace) fn quit_after_confirmation(&mut self, cx: &mut Context<Self>) {
        request_app_quit(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;

    #[gpui::test]
    fn workspace_quit_requires_confirmation_from_keyboard_and_window_close(
        cx: &mut TestAppContext,
    ) {
        let executable = std::env::current_exe().unwrap();
        let fixture_key = "OXIDETERM_HISTORY_QUIT_TEST_DIR";
        let Some(fixture_dir) = std::env::var_os(fixture_key) else {
            // Workspace storage is process-wide; isolate it from the user's installation.
            let directory = tempfile::tempdir_in(executable.parent().unwrap()).unwrap();
            let child = directory.path().join(executable.file_name().unwrap());
            std::fs::hard_link(&executable, &child).unwrap();
            std::fs::write(directory.path().join("portable"), []).unwrap();
            let output = std::process::Command::new(child)
                .arg(cx.test_function_name().unwrap())
                .arg("--nocapture")
                .env(fixture_key, directory.path())
                .env_remove("APPIMAGE")
                .current_dir(directory.path())
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            return;
        };
        let settings_path = default_settings_path();
        assert!(settings_path.starts_with(PathBuf::from(fixture_dir)));
        let mut store = SettingsStore::load_from_path(&settings_path).unwrap();
        store.settings_mut().ssh_config.auto_load_hosts = false;
        store.settings_mut().onboarding_completed = true;
        store.settings_mut().general.minimize_to_tray_on_close = false;
        store.settings_mut().appearance.animation_speed = oxideterm_settings::AnimationSpeed::Off;
        store.save().unwrap();
        cx.executor().allow_parking();
        let (shell, cx) = cx.add_window_view(|window, cx| {
            let workspace = cx.new(|cx| WorkspaceApp::new(window, cx, None, None).unwrap());
            WorkspaceWindowShell::new(workspace, window, cx)
        });
        let workspace = shell.read_with(cx, |shell, _| shell.session_entity());
        cx.run_until_parked();

        let close_session = workspace.clone();
        cx.update(|window, cx| {
            oxideterm_desktop_presence::set_keep_running_on_close(false);
            oxideterm_desktop_presence::install_main_window_close_guard(
                window,
                cx,
                move |_, cx| {
                    close_session
                        .update(cx, |workspace, cx| workspace.request_application_quit(cx));
                    false
                },
            );
            cx.bind_keys(crate::keybindings::startup_key_bindings(&Default::default()));
        });
        // No click precedes the shortcut: startup must provide a working keyboard dispatch path.
        for close_window in [false, true] {
            if close_window {
                cx.update(|window, cx| window.request_close(cx));
            } else {
                cx.simulate_keystrokes(if cfg!(target_os = "macos") {
                    "cmd-q"
                } else {
                    "ctrl-q"
                });
            }
            cx.update(|window, cx| window.draw(cx).clear(cx));
            workspace.read_with(cx, |workspace, cx| {
                assert_eq!(
                    workspace.tab_host.read(cx).close_confirm(),
                    Some(&TabCloseConfirm::ApplicationQuit)
                );
            });
            cx.simulate_keystrokes("escape");
            cx.update(|window, cx| window.draw(cx).clear(cx));
            workspace.read_with(cx, |workspace, cx| {
                assert_eq!(workspace.tab_host.read(cx).close_confirm(), None);
            });
        }
        let retained_root =
            cx.update(|window, _| window.root::<WorkspaceWindowShell>().flatten().unwrap());
        assert_eq!(retained_root, shell);
    }
}
