use super::*;
use oxideterm_gpui_shell::tabs::geometry::{
    TabStripLayout, TabStripState, VERTICAL_TAB_HEADER_HEIGHT, VERTICAL_TAB_ROW_HEIGHT,
};

impl WorkspaceApp {
    pub(super) fn tab_strip_layout(&self, window: &Window, cx: &App) -> TabStripLayout {
        self.measure_tab_strip(&self.main_window_tabs.read(cx).state, window, cx)
    }
    pub(super) fn measure_tab_strip(
        &self,
        state: &TabStripState,
        _window: &Window,
        cx: &App,
    ) -> TabStripLayout {
        let returning = self
            .detached_tab_return_drag
            .filter(|drag| drag.active)
            .and_then(|drag| {
                let bounds = self.main_window_tabbar_drop_bounds?;
                if !bounds.contains(&gpui::point(
                    px(drag.current_screen_x),
                    px(drag.current_screen_y),
                )) {
                    return None;
                }
                let tab = self.tab_by_id(drag.tab_id, cx)?;
                Some((
                    tab.id,
                    VERTICAL_TAB_ROW_HEIGHT,
                    drag.current_screen_y
                        - f32::from(
                            bounds.top()
                                + px(VERTICAL_TAB_HEADER_HEIGHT)
                                + state.scroll_handle.offset().y,
                        ),
                ))
            });
        state.layout(
            self.main_tabs(cx)
                .map(|(_, tab)| (tab.id, VERTICAL_TAB_ROW_HEIGHT)),
            returning,
            &self.tokens,
            cx.background_executor().now(),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn tab_strip_fixture(
        cx: &mut gpui::TestAppContext,
    ) -> Option<(Entity<WorkspaceApp>, &mut gpui::VisualTestContext)> {
        let executable = std::env::current_exe().unwrap();
        let fixture_key = "OXIDETERM_TAB_LAYOUT_TEST_DIR";
        let Some(directory) = std::env::var_os(fixture_key) else {
            // Workspace storage is process-wide; do not touch user settings.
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
            return None;
        };
        assert!(default_settings_path().starts_with(PathBuf::from(directory)));
        let mut settings = SettingsStore::load_from_path(default_settings_path()).unwrap();
        settings.settings_mut().ssh_config.auto_load_hosts = false;
        settings.settings_mut().onboarding_completed = true;
        settings.save().unwrap();
        cx.executor().allow_parking();
        let (shell, cx) = cx.add_window_view(|window, cx| {
            let workspace = cx.new(|cx| WorkspaceApp::new(window, cx, None, None).unwrap());
            workspace.update(cx, |workspace, cx| {
                workspace.tokens.motion.enabled = false;
                workspace.tab_host.update(cx, |host, _| {
                    host.insert_and_select_main_tab(Tab {
                        id: TabId(101),
                        kind: TabKind::SessionManager,
                        title: "设置".into(),
                        title_source: TabTitleSource::Static,
                        root_pane: None,
                        active_pane_id: None,
                    });
                });
            });
            window_shell::WorkspaceWindowShell::new(workspace, window, cx)
        });
        let workspace = shell.read_with(cx, |shell, _| shell.session_entity());
        Some((workspace, cx))
    }

    #[gpui::test]
    fn holding_a_tab_at_either_edge_scrolls_to_its_drop_slot(cx: &mut gpui::TestAppContext) {
        let Some((workspace, cx)) = tab_strip_fixture(cx) else {
            return;
        };
        cx.simulate_resize(gpui::size(px(900.0), px(700.0)));
        workspace.update(cx, |workspace, cx| {
            workspace.tab_host.update(cx, |host, _| {
                for id in 102..=115 {
                    host.insert_and_select_main_tab(Tab {
                        id: TabId(id),
                        kind: TabKind::SessionManager,
                        title: format!("Terminal session {id}"),
                        title_source: TabTitleSource::Static,
                        root_pane: None,
                        active_pane_id: None,
                    });
                }
            });
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let viewport = cx.debug_bounds("workspace-tab-scroll-viewport").unwrap();
        let modifiers = gpui::Modifiers::default();
        let offset = |cx: &gpui::VisualTestContext| {
            workspace.read_with(cx, |w, cx| {
                w.main_window_tabs.read(cx).state.scroll_handle.offset().y
            })
        };
        let hold = |cx: &mut gpui::VisualTestContext, frames| {
            // No fresh pointer events. Service only frames requested by the window.
            for _ in 0..frames {
                cx.executor().advance_clock(Duration::from_millis(16));
                cx.update(|window, cx| {
                    if window.simulate_next_frame(cx) != 0 {
                        window.draw(cx).clear(cx);
                    }
                });
            }
        };
        for down in [true, false] {
            let tab = cx.debug_bounds("workspace-tab-101").unwrap();
            let edge = if down {
                viewport.bottom() - px(2.0)
            } else {
                viewport.top() + px(2.0)
            };
            let pointer = gpui::point(tab.center().x, edge);
            cx.simulate_mouse_down(tab.center(), MouseButton::Left, modifiers);
            cx.simulate_mouse_move(pointer, Some(MouseButton::Left), modifiers);
            cx.update(|window, cx| window.draw(cx).clear(cx));
            let initial = offset(cx);
            hold(cx, 4);
            let scrolled = offset(cx);
            assert!(
                if down {
                    scrolled < initial
                } else {
                    scrolled > initial
                },
                "holding the pointer must scroll beyond the initial move"
            );
            if down {
                cx.simulate_mouse_move(viewport.center(), Some(MouseButton::Left), modifiers);
                let paused = offset(cx);
                hold(cx, 4);
                assert_eq!(offset(cx), paused, "leaving the edge must stop scrolling");
                cx.simulate_mouse_move(pointer, Some(MouseButton::Left), modifiers);
                cx.update(|window, cx| window.draw(cx).clear(cx));
            }
            hold(cx, 150);
            cx.simulate_mouse_up(pointer, MouseButton::Left, modifiers);
            cx.update(|window, cx| window.draw(cx).clear(cx));
            workspace.read_with(cx, |w, cx| {
                let actual: Vec<_> = w.main_tabs(cx).map(|(_, tab)| tab.id).collect();
                let mut expected: Vec<_> = (102..=115).map(TabId).collect();
                expected.insert(if down { expected.len() } else { 0 }, TabId(101));
                assert_eq!(actual, expected);
            });
        }
    }

    #[gpui::test]
    fn reduced_motion_releases_tab_height_at_the_end_of_the_fade(cx: &mut gpui::TestAppContext) {
        let Some((workspace, cx)) = tab_strip_fixture(cx) else {
            return;
        };
        cx.simulate_resize(gpui::size(px(900.0), px(700.0)));
        workspace.update(cx, |workspace, cx| {
            workspace
                .tokens
                .apply_motion(oxideterm_theme::UiMotionProfile::Reduced);
            workspace.tab_host.update(cx, |host, _| {
                host.insert_and_select_main_tab(Tab {
                    id: TabId(102),
                    kind: TabKind::SessionManager,
                    title: "Adjacent tab".into(),
                    title_source: TabTitleSource::Static,
                    root_pane: None,
                    active_pane_id: None,
                });
            });
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let closing = cx.debug_bounds("workspace-tab-101").unwrap();
        let adjacent = cx.debug_bounds("workspace-tab-102").unwrap();
        cx.update(|window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.close_tab_by_id(TabId(101), window, cx);
            });
        });
        while cx.executor().tick() {}
        // The Reduced control tier fades out in 78 ms without shrinking.
        cx.executor().advance_clock(Duration::from_millis(77));
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let exiting = cx.debug_bounds("workspace-tab-exit-101").unwrap();
        assert_eq!(exiting.size.height, px(VERTICAL_TAB_ROW_HEIGHT));
        assert_eq!(
            cx.debug_bounds("workspace-tab-102").unwrap().top(),
            adjacent.top()
        );

        cx.executor().advance_clock(Duration::from_millis(1));
        while cx.executor().tick() {}
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("workspace-tab-exit-101").is_none());
        assert_eq!(
            cx.debug_bounds("workspace-tab-102").unwrap().top(),
            closing.top()
        );
    }

    #[gpui::test]
    fn vertical_tab_strip_stacks_rows_and_reorders_vertically(cx: &mut gpui::TestAppContext) {
        let Some((workspace, cx)) = tab_strip_fixture(cx) else {
            return;
        };
        cx.simulate_resize(gpui::size(px(1200.0), px(700.0)));
        cx.update(|window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.tab_host.update(cx, |host, _| {
                    for (id, title) in [(102, "家里的主机"), (103, "IDE · Work")] {
                        host.insert_and_select_main_tab(Tab {
                            id: TabId(id),
                            kind: TabKind::SessionManager,
                            title: title.into(),
                            title_source: TabTitleSource::Static,
                            root_pane: None,
                            active_pane_id: None,
                        });
                    }
                });
            });
            window.draw(cx).clear(cx);
        });
        let first = cx.debug_bounds("workspace-tab-101").unwrap();
        let second = cx.debug_bounds("workspace-tab-102").unwrap();
        let last = cx.debug_bounds("workspace-tab-103").unwrap();
        assert!(second.top() > first.top());
        assert!(last.top() > second.top());
        cx.simulate_mouse_down(
            first.center(),
            MouseButton::Left,
            gpui::Modifiers::default(),
        );
        cx.simulate_mouse_move(
            gpui::point(last.center().x, last.bottom() - px(2.0)),
            Some(MouseButton::Left),
            gpui::Modifiers::default(),
        );
        cx.simulate_mouse_up(
            gpui::point(last.center().x, last.bottom() - px(2.0)),
            MouseButton::Left,
            gpui::Modifiers::default(),
        );
        workspace.read_with(cx, |workspace, cx| {
            assert_eq!(
                workspace
                    .main_tabs(cx)
                    .map(|(_, tab)| tab.id)
                    .collect::<Vec<_>>(),
                vec![TabId(102), TabId(103), TabId(101)]
            );
        });
    }
}
