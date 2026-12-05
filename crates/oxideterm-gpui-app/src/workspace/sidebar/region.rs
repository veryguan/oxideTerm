use super::*;

#[cfg(test)]
use oxideterm_gpui_shell::{sidebar_resize_hotzone_origin, workspace_sidebar_resize_cursor};
#[cfg(test)]
use oxideterm_gpui_ui::separator::{SIDEBAR_RESIZE_HOTZONE_WIDTH, sidebar_resize_hotzone_chrome};
const EMBEDDED_SFTP_SPLIT_HANDLE_SIZE: f32 = 7.0;
const EMBEDDED_SFTP_SPLIT_LINE_SIZE: f32 = 1.0;
const EMBEDDED_SFTP_SPLIT_HOVER_ALPHA: u32 = 0x1f;

impl WorkspaceApp {
    pub(in crate::workspace) fn render_sidebar_region(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .relative()
            .w(px(self.sidebar_panel_width()))
            .h_full()
            .child(self.render_sidebar(window, cx))
            .into_any_element()
    }

    pub(in crate::workspace) fn render_sidebar(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.tokens.ui;
        let panel_section = self.effective_sidebar_panel_section();
        let transition_gen = self.rails.section_transition(panel_section);
        let sidebar_content = self.render_sidebar_content(window, cx);
        let body_content = {
            let body = div()
                .flex_1()
                .min_h_0()
                .w_full()
                .flex()
                .flex_col()
                .child(sidebar_content);
            if let Some(transition_gen) = transition_gen {
                oxideterm_gpui_ui::motion::slide_fade_in_x(
                    &self.tokens,
                    ("sidebar-section-body", transition_gen as usize),
                    body,
                    -10.0,
                    oxideterm_gpui_ui::motion::MotionDuration::Micro,
                )
            } else {
                body.into_any_element()
            }
        };
        let sidebar = div()
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            // The overlaid resize hotzone owns the seam without reserving an
            // untinted layout border between the sidebar and main content.
            .child(self.render_sidebar_header(cx))
            .when(
                panel_section == SidebarSection::Sessions
                    && self
                        .disclosure_motions
                        .retained("session-search", self.session_search_open),
                |panel| {
                    panel.child(
                        self.disclosure_motions.render(
                            "session-search",
                            &self.tokens,
                            div()
                                .flex_none()
                                .overflow_hidden()
                                .child(self.render_session_search_input(cx)),
                            Some(36.0),
                        ),
                    )
                },
            )
            .when(
                panel_section == SidebarSection::Connections
                    && self.disclosure_motions.retained(
                        "session-manager-search",
                        self.connections
                            .session_manager
                            .read(cx)
                            .sidebar_search_open,
                    ),
                |panel| {
                    panel.child(
                        self.disclosure_motions.render(
                            "session-manager-search",
                            &self.tokens,
                            div()
                                .flex_none()
                                .overflow_hidden()
                                .child(self.render_session_manager_search_input(cx)),
                            Some(36.0),
                        ),
                    )
                },
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    // Match the activity bar and context sidebar base surface
                    // so the full-height navigation body does not read as a card.
                    .bg(self.workspace_sidebar_background(theme.shell_bg()))
                    .child(body_content),
            )
            .when(panel_section == SidebarSection::Sessions, |sidebar| {
                sidebar.child(self.render_active_sessions_footer(cx))
            })
            .into_any_element();
        if self.window_background_preferences().is_some() {
            oxideterm_gpui_ui::surface::tab_surface(&self.tokens, sidebar)
        } else {
            sidebar
        }
    }

    pub(in crate::workspace) fn render_sidebar_header(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.tokens.ui;
        let panel_section = self.effective_sidebar_panel_section();
        let plugin_panel_title = (panel_section == SidebarSection::Extensions)
            .then(|| {
                self.plugin_manager_state(cx)
                    .active_sidebar_panel
                    .as_ref()
                    .and_then(|selection| {
                        self.plugin_entity
                            .read(cx)
                            .registry()
                            .contributions()
                            .runtime_sidebar_panels()
                            .into_iter()
                            .find(|panel| {
                                panel.plugin_id == selection.plugin_id
                                    && panel.panel_id == selection.panel_id
                            })
                            .map(|panel| panel.title)
                    })
            })
            .flatten();
        let title_key = match panel_section {
            SidebarSection::Forwards => "forwards.table.title",
            SidebarSection::Extensions => "sidebar.panels.plugins",
            SidebarSection::Notifications => "sidebar.panels.event_log",
            SidebarSection::Connections => "sidebar.panels.connections_header",
            _ => "sidebar.panels.sessions_header",
        };
        let title = plugin_panel_title.unwrap_or_else(|| self.i18n.t(title_key));
        let transition_gen = self.rails.section_transition(panel_section);
        let title_inner = div()
            .flex()
            .items_center()
            .truncate()
            .text_size(px(self.tokens.metrics.sidebar_title_font_size))
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(rgb(theme.text_secondary))
            // A title inside the native drag region must never start
            // read-only text selection or retain pointer ownership.
            .child(self.render_display_text_with_role(
                SelectableTextRole::NonSelectable,
                "sidebar-header-title",
                title_key,
                title,
                theme.text_muted,
                cx,
            ));
        let title_element = if let Some(transition_gen) = transition_gen {
            oxideterm_gpui_ui::motion::fade_in(
                &self.tokens,
                ("sidebar-header-title", transition_gen as usize),
                title_inner,
                oxideterm_gpui_ui::motion::MotionDuration::Micro,
            )
        } else {
            title_inner.into_any_element()
        };
        let mut header = div()
            // Align sidebar titles with the neighboring workspace tab bar.
            .h(px(self.tokens.metrics.tabbar_height))
            .flex_none()
            .flex()
            .flex_row()
            .items_center()
            // Use the same image-background opacity as the adjacent tab bar
            // without stacking it over the sidebar body's translucent tint.
            .bg(self.workspace_chrome_background(theme.shell_bg()))
            .border_b_1()
            .border_color(self.workspace_chrome_divider())
            .px(px(10.0))
            .gap(px(4.0))
            .child(self.render_window_drag_content_region(
                "sidebar-header-title-drag-region",
                title_element,
                cx,
            ));
        if panel_section == SidebarSection::Sessions {
            let view_icon = match self.active_session_sidebar_view_mode {
                ActiveSessionSidebarViewMode::Tree => LucideIcon::Folder,
                ActiveSessionSidebarViewMode::Host => LucideIcon::Server,
            };
            let actions = div()
                .flex()
                .items_center()
                .child(self.render_session_search_button(cx))
                .child(self.render_session_sort_button(cx))
                .child(self.render_sidebar_action(
                    view_icon,
                    SidebarActionKind::ToggleSessionView,
                    cx,
                ))
                .child(self.render_sidebar_action(
                    LucideIcon::Plus,
                    SidebarActionKind::NewConnection,
                    cx,
                ));
            header = header.child(if let Some(transition_gen) = transition_gen {
                oxideterm_gpui_ui::motion::fade_in(
                    &self.tokens,
                    ("sidebar-header-actions", transition_gen as usize),
                    actions,
                    oxideterm_gpui_ui::motion::MotionDuration::Micro,
                )
            } else {
                actions.into_any_element()
            });
        }
        if panel_section == SidebarSection::Connections {
            let workspace = cx.entity();
            // Match the tab form's sort trigger, which reflects the current
            // sort direction instead of a static glyph.
            let sort_direction = self.connections.session_manager.read(cx).sort_direction;
            let sort_action = self.render_sidebar_action(
                sort_direction.icon(),
                SidebarActionKind::ToggleSessionSort,
                cx,
            );
            let actions = div()
                .flex()
                .items_center()
                .child(self.connections.session_manager_sidebar_search_button())
                .child(
                    div()
                        .id("sidebar-session-manager-sort")
                        .child(select_anchor_probe(
                            SelectAnchorId::SessionManagerSidebarSort,
                            sort_action,
                            move |anchor, _window, cx| {
                                let _ = workspace.update(cx, |this, cx| {
                                    this.update_select_anchor(anchor, cx);
                                });
                            },
                        )),
                )
                .child(self.render_sidebar_action(
                    LucideIcon::ExternalLink,
                    SidebarActionKind::OpenSessionManagerTab,
                    cx,
                ))
                .child(self.render_sidebar_action(
                    LucideIcon::Plus,
                    SidebarActionKind::NewConnection,
                    cx,
                ));
            header = header.child(if let Some(transition_gen) = transition_gen {
                oxideterm_gpui_ui::motion::fade_in(
                    &self.tokens,
                    ("sidebar-header-actions", transition_gen as usize),
                    actions,
                    oxideterm_gpui_ui::motion::MotionDuration::Micro,
                )
            } else {
                actions.into_any_element()
            });
        }
        header.into_any_element()
    }

    pub(in crate::workspace) fn render_sidebar_action(
        &self,
        icon: LucideIcon,
        action: SidebarActionKind,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.tokens.ui;
        let label = match action {
            SidebarActionKind::ToggleSessionView => match self.active_session_sidebar_view_mode {
                ActiveSessionSidebarViewMode::Tree => self.i18n.t("sidebar.tooltips.switch_host"),
                ActiveSessionSidebarViewMode::Host => self.i18n.t("sidebar.tooltips.switch_tree"),
            },
            SidebarActionKind::NewConnection => self.i18n.t("sidebar.tooltips.new_connection"),
            SidebarActionKind::OpenSessionManagerTab => self.i18n.t("sidebar.tooltips.open_in_tab"),
            SidebarActionKind::ToggleSessionSort => self.i18n.t("sidebar.tooltips.sort"),
        };

        let host_view_active = action == SidebarActionKind::ToggleSessionView
            && self.active_session_sidebar_view_mode == ActiveSessionSidebarViewMode::Host;
        let sort_active = action == SidebarActionKind::ToggleSessionSort
            && self.connections.session_manager.read(cx).sidebar_sort_open;
        let active = host_view_active || sort_active;

        div()
            .ml(px(2.0))
            .child(self.workspace_tooltip_icon_button(
                icon,
                self.tokens.metrics.sidebar_action_icon_size,
                rgb(if active { theme.text } else { theme.text_muted }),
                IconButtonOptions {
                    has_background: active,
                    background: active.then_some(rgb(theme.bg_active)),
                    hover_background: Some(rgb(theme.bg_hover)),
                    ..IconButtonOptions::opaque_toolbar(
                        self.tokens.metrics.sidebar_action_size,
                        ButtonRadius::Md,
                    )
                },
                label,
                "sidebar-action",
                false,
                cx.listener(move |this, _event, window, cx| {
                    match action {
                        SidebarActionKind::ToggleSessionView => {
                            this.toggle_active_session_sidebar_view(cx)
                        }
                        SidebarActionKind::NewConnection => {
                            this.open_new_connection_form(window, cx)
                        }
                        SidebarActionKind::OpenSessionManagerTab => {
                            // Jump to the tab form: move the sidebar body off the
                            // session manager so the two views stay mutually exclusive.
                            this.set_sidebar_section(SidebarSection::Sessions, cx);
                            this.open_session_manager_tab(window, cx);
                        }
                        SidebarActionKind::ToggleSessionSort => {
                            this.connections.session_manager.update(cx, |manager, cx| {
                                manager.set_sidebar_sort_open(!manager.sidebar_sort_open, cx);
                            });
                            cx.notify();
                        }
                    }
                    cx.stop_propagation();
                }),
                cx.entity(),
            ))
            .into_any_element()
    }

    pub(in crate::workspace) fn render_session_manager_search_input(
        &self,
        _cx: &mut Context<Self>,
    ) -> AnyElement {
        self.connections.session_manager_sidebar_search()
    }

    pub(in crate::workspace) fn render_sidebar_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let panel_section = self.effective_sidebar_panel_section();
        if matches!(
            panel_section,
            SidebarSection::Sessions | SidebarSection::Connections
        ) {
            let navigator = if panel_section == SidebarSection::Sessions {
                self.render_active_sessions_sidebar_content(cx)
            } else {
                self.render_session_manager_sidebar_surface(window, cx)
            };
            if self.embedded_sftp_node_id.is_none() {
                return navigator;
            }
            let sftp = self.render_sftp_sidebar_surface(window, cx);
            let session_fraction = self
                .settings_store
                .settings()
                .sftp
                .sidebar_session_fraction
                .clamp(
                    EMBEDDED_SFTP_MIN_SESSION_FRACTION,
                    EMBEDDED_SFTP_MAX_SESSION_FRACTION,
                );
            let file_fraction = 1.0 - session_fraction;
            let split_line_top =
                (EMBEDDED_SFTP_SPLIT_HANDLE_SIZE - EMBEDDED_SFTP_SPLIT_LINE_SIZE) / 2.0;
            let split_line_color = if self.embedded_sftp_sidebar_resizing {
                rgb(self.tokens.ui.accent)
            } else {
                rgb(self.tokens.ui.border)
            };
            let split_hover_bg =
                rgba((self.tokens.ui.accent << 8) | EMBEDDED_SFTP_SPLIT_HOVER_ALPHA);
            // Embedded SFTP is a subordinate surface of the visible navigator
            // panel (Active Sessions or the Session Manager sidebar form). The
            // upper navigator and lower file browser scroll independently,
            // while the divider keeps them visually in one sidebar shell.
            return div()
                .flex_1()
                .min_h(px(0.0))
                .w_full()
                .flex()
                .flex_col()
                .overflow_hidden()
                .child(
                    div()
                        .flex_grow_0()
                        .flex_shrink_1()
                        .flex_basis(relative(session_fraction))
                        .min_h(px(0.0))
                        .flex()
                        .flex_col()
                        .overflow_hidden()
                        .child(navigator),
                )
                .child(
                    div()
                        .id("embedded-sftp-sidebar-splitter")
                        .flex_none()
                        .relative()
                        .h(px(EMBEDDED_SFTP_SPLIT_HANDLE_SIZE))
                        .w_full()
                        .cursor(CursorStyle::ResizeRow)
                        .hover(move |handle| handle.bg(split_hover_bg))
                        .child(
                            div()
                                .absolute()
                                .left_0()
                                .right_0()
                                .top(px(split_line_top))
                                .h(px(EMBEDDED_SFTP_SPLIT_LINE_SIZE))
                                .bg(split_line_color),
                        )
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, event: &MouseDownEvent, window, cx| {
                                this.start_embedded_sftp_sidebar_resize(event, window, cx);
                                window.prevent_default();
                                cx.stop_propagation();
                            }),
                        ),
                )
                .child(
                    div()
                        .flex_grow_0()
                        .flex_shrink_1()
                        .flex_basis(relative(file_fraction))
                        .min_h(px(0.0))
                        .flex()
                        .flex_col()
                        .overflow_hidden()
                        .child(sftp),
                )
                .into_any_element();
        }
        if panel_section == SidebarSection::Extensions {
            return self.render_native_plugin_sidebar_content(cx);
        }
        if panel_section == SidebarSection::Forwards {
            // Tauri only persists these command-palette section keys here; it
            // does not reuse the Sessions empty state for their sidebar body.
            return self.render_blank_sidebar_content();
        }
        self.render_empty_sessions_sidebar_content(cx)
    }

    pub(in crate::workspace) fn render_blank_sidebar_content(&self) -> AnyElement {
        div().flex_1().w_full().into_any_element()
    }

    pub(in crate::workspace) fn render_sidebar_empty_state(
        &self,
        icon: LucideIcon,
        title_id: &'static str,
        title: String,
        subtitle: Option<(&'static str, String)>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.tokens.ui;
        div()
            .flex_1()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .px(px(self.tokens.metrics.empty_sidebar_padding_x))
            .text_color(rgb(theme.text_muted))
            .child(
                div()
                    .w_full()
                    .h(px(self.tokens.metrics.empty_sidebar_height))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .child(div().mb_3().child(Self::render_lucide_icon(
                        icon,
                        self.tokens.metrics.empty_sidebar_icon_size,
                        rgba((theme.text_muted << 8) | 0x4d),
                    )))
                    .child(
                        div()
                            .w_full()
                            .text_center()
                            .text_size(px(self.tokens.metrics.empty_sidebar_title_font_size))
                            .text_color(rgb(theme.text_muted))
                            // Empty-state guidance is interface chrome, not
                            // user data that should start a text selection.
                            .child(self.render_display_text_with_role(
                                SelectableTextRole::NonSelectable,
                                title_id,
                                (),
                                title,
                                theme.text_muted,
                                cx,
                            )),
                    )
                    .when_some(subtitle, |empty, (subtitle_id, subtitle)| {
                        empty.child(
                            div()
                                .mt_1()
                                .w_full()
                                .text_center()
                                .text_size(px(self.tokens.metrics.empty_sidebar_subtitle_font_size))
                                .text_color(rgb(theme.text_muted))
                                .child(self.render_display_text_with_role(
                                    SelectableTextRole::NonSelectable,
                                    subtitle_id,
                                    (),
                                    subtitle,
                                    theme.text_muted,
                                    cx,
                                )),
                        )
                    }),
            )
            .into_any_element()
    }

    pub(in crate::workspace) fn render_empty_sessions_sidebar_content(
        &self,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.render_sidebar_empty_state(
            LucideIcon::Server,
            "sessions-sidebar-empty-title",
            self.i18n.t("sessions.tree.no_sessions"),
            Some((
                "sessions-sidebar-empty-subtitle",
                self.i18n.t("sessions.tree.click_to_add"),
            )),
            cx,
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::workspace) enum SidebarActionKind {
    ToggleSessionView,
    NewConnection,
    OpenSessionManagerTab,
    ToggleSessionSort,
}

#[cfg(test)]
mod sidebar_resize_region_tests {
    use super::*;
    use std::{cell::Cell, rc::Rc};

    use gpui::{
        Context, CursorStyle, IntoElement, Modifiers, MouseButton, ParentElement, Point, Render,
        Styled, TestAppContext, Window, canvas, div, px, size,
    };

    struct SidebarSurfaceView(Entity<WorkspaceApp>);

    impl Render for SidebarSurfaceView {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.0.update(cx, |workspace, cx| {
                let env = workspace.shell_environment();
                div()
                    .size_full()
                    .flex()
                    .child(workspace.render_activity_bar(&env, cx))
                    .child(workspace.render_sidebar_region(window, cx))
            })
        }
    }

    fn isolated_sidebar_settings(cx: &mut TestAppContext) -> Option<SettingsStore> {
        let executable = std::env::current_exe().unwrap();
        let fixture_key = "OXIDETERM_SIDEBAR_SEAM_TEST_DIR";
        let Some(fixture_dir) = std::env::var_os(fixture_key) else {
            // Portable storage isolates the real workspace from user settings and plugins.
            let directory = tempfile::tempdir_in(executable.parent().unwrap()).unwrap();
            let child = directory.path().join(executable.file_name().unwrap());
            fs::hard_link(&executable, &child).unwrap();
            fs::write(directory.path().join("portable"), []).unwrap();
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
        let settings_path = default_settings_path();
        assert!(settings_path.starts_with(PathBuf::from(fixture_dir)));
        let mut settings = SettingsStore::load_from_path(settings_path).unwrap();
        settings.settings_mut().ssh_config.auto_load_hosts = false;
        settings.settings_mut().onboarding_completed = true;
        cx.executor().allow_parking();
        Some(settings)
    }

    #[gpui::test]
    fn sidebar_tints_reach_the_seams_without_exposing_wallpaper(cx: &mut TestAppContext) {
        let Some(mut settings) = isolated_sidebar_settings(cx) else {
            return;
        };
        settings.save().unwrap();
        let (view, cx) = cx.add_window_view(|window, cx| {
            SidebarSurfaceView(cx.new(|cx| {
                let mut workspace = WorkspaceApp::new(window, cx, None, None).unwrap();
                workspace.active_background.enabled = true;
                workspace.active_background.image = Some("seam-fixture.png".into());
                workspace.active_background.scope = oxideterm_settings::BackgroundScope::Window;
                workspace.render_policy.allow_background_images = true;
                // Dark shell chrome uses the panel surface, distinct from the canvas.
                workspace.tokens.ui.bg = 0x050607;
                workspace.tokens.ui.bg_panel = 0x102030;
                workspace.tokens.metrics.sidebar_vibrancy_alpha = 0.5;
                workspace
                    .rails
                    .left
                    .set_width(300.0, true, &workspace.tokens);
                workspace
            }))
        });
        cx.simulate_resize(size(px(800.0), px(600.0)));
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let activity_width = view.read_with(cx, |view, cx| {
            view.0.read(cx).tokens.metrics.activity_bar_width
        });
        cx.update(|window, _| {
            let tint: gpui::Hsla = rgba(0x10203080).into();
            let scale = window.scale_factor();
            let quads = window.painted_quads();
            for (left, right) in [(0.0, activity_width), (activity_width, 300.0)] {
                let body = quads
                    .iter()
                    .filter(|quad| {
                        quad.background.as_solid() == Some(tint)
                            && (quad.bounds.left().0 / scale - left).abs() < 0.01
                    })
                    .max_by(|a, b| {
                        a.bounds
                            .size
                            .height
                            .partial_cmp(&b.bounds.size.height)
                            .unwrap()
                    })
                    .expect("sidebar body tint");
                assert_eq!(
                    body.bounds.right().0 / scale,
                    right,
                    "the body must cover the border slot, not expose a bright wallpaper strip"
                );
            }
        });
    }

    #[gpui::test]
    fn sidebar_resize_cursor_follows_the_handle_after_release(cx: &mut TestAppContext) {
        let Some(mut settings) = isolated_sidebar_settings(cx) else {
            return;
        };
        let config = settings.settings_mut();
        config.appearance.animation_speed = oxideterm_settings::AnimationSpeed::Off;
        config.sidebar_ui.collapsed = false;
        config.sidebar_ui.width = 280;
        settings.save().unwrap();
        let (shell, cx) = cx.add_window_view(|window, cx| {
            let workspace = cx.new(|cx| WorkspaceApp::new(window, cx, None, None).unwrap());
            super::super::window_shell::WorkspaceWindowShell::new(workspace, window, cx)
        });
        let workspace = shell.read_with(cx, |shell, _| shell.session_entity());
        let viewport_width = 1200.0;
        cx.simulate_resize(size(px(viewport_width), px(700.0)));
        cx.update(|window, cx| window.draw(cx).clear(cx));

        {
            let seam = |cx: &gpui::VisualTestContext| {
                workspace.read_with(cx, |workspace, _| workspace.rails.left.width())
            };
            let handle = |cx: &gpui::VisualTestContext| gpui::point(px(seam(cx) - 3.0), px(180.0));
            let modifiers = Modifiers::default();
            let before = seam(cx);
            let grip = handle(cx);
            cx.simulate_mouse_move(grip, None, modifiers);
            assert_eq!(
                cx.update(|window, _| window.cursor_style_for_test()),
                CursorStyle::ResizeColumn
            );
            cx.simulate_mouse_down(grip, MouseButton::Left, modifiers);
            cx.update(|window, cx| window.draw(cx).clear(cx));
            let moved = gpui::point(grip.x + px(48.0), grip.y);
            cx.simulate_mouse_move(moved, Some(MouseButton::Left), modifiers);
            assert!((seam(cx) - before).abs() > 30.0);
            assert_eq!(
                cx.update(|window, _| window.cursor_style_for_test()),
                CursorStyle::ResizeColumn
            );

            // Release without sending a final move to the captured resize overlay.
            let outside = gpui::point(moved.x, px(-12.0));
            cx.simulate_mouse_up(outside, MouseButton::Left, modifiers);
            cx.update(|window, cx| window.draw(cx).clear(cx));
            assert_eq!(
                cx.update(|window, _| window.cursor_style_for_test()),
                CursorStyle::Arrow,
                "left sidebar held the cursor after releasing outside the window"
            );
            let released = seam(cx);
            cx.simulate_mouse_move(gpui::point(px(600.0), px(180.0)), None, modifiers);
            assert_eq!(seam(cx), released);

            let grip = handle(cx);
            cx.simulate_mouse_move(grip, None, modifiers);
            assert_eq!(
                cx.update(|window, _| window.cursor_style_for_test()),
                CursorStyle::ResizeColumn
            );
            cx.simulate_mouse_down(grip, MouseButton::Left, modifiers);
            cx.update(|window, cx| window.draw(cx).clear(cx));
            // The initial press moves the seam to the pointer.
            cx.simulate_mouse_up(handle(cx), MouseButton::Left, modifiers);
            cx.update(|window, cx| window.draw(cx).clear(cx));
            assert_eq!(
                cx.update(|window, _| window.cursor_style_for_test()),
                CursorStyle::ResizeColumn,
                "the cursor should still show resize while over the released handle"
            );
            cx.simulate_mouse_move(gpui::point(px(600.0), px(180.0)), None, modifiers);
            assert_eq!(
                cx.update(|window, _| window.cursor_style_for_test()),
                CursorStyle::Arrow
            );

            cx.update(|window, _| window.activate_window());
            let grip = handle(cx);
            cx.simulate_mouse_move(grip, None, modifiers);
            cx.simulate_mouse_down(grip, MouseButton::Left, modifiers);
            let resizing = |cx: &gpui::VisualTestContext| {
                workspace.read_with(cx, |workspace, _| workspace.rails.left.resizing())
            };
            assert!(resizing(cx));
            cx.deactivate_window();
            assert!(
                !resizing(cx),
                "left sidebar kept the drag after focus loss"
            );
        }
    }

    struct TestLeftSidebarChrome {
        total_width: f32,
        resize_started: Rc<Cell<bool>>,
    }

    impl Render for TestLeftSidebarChrome {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let resize_started = self.resize_started.clone();
            div()
                .relative()
                .size_full()
                .child(
                    div()
                        .w(px(self.total_width))
                        .h_full()
                        .debug_selector(|| "left-frame".to_string())
                        // Simulate loaded sidebar content owning the full visible surface.
                        .child(div().absolute().size_full().occlude())
                        // Simulate a custom-painted child requesting a window-wide cursor.
                        .child(canvas(
                            |_, _, _| (),
                            |_, _, window, _| {
                                window.set_window_cursor_style(CursorStyle::Arrow);
                            },
                        )),
                )
                .child(
                    sidebar_resize_hotzone_chrome("left-hotzone-element", rgba(0x000000ff), true)
                        .left(px(sidebar_resize_hotzone_origin(self.total_width)))
                        .top_0()
                        .bottom_0()
                        .debug_selector(|| "left-hotzone".to_string())
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |_, _event, _window, _cx| {
                                resize_started.set(true);
                            }),
                        )
                        .child(workspace_sidebar_resize_cursor()),
                )
        }
    }

    pub(in crate::workspace) fn right_edge(bounds: &gpui::Bounds<gpui::Pixels>) -> f32 {
        f32::from(bounds.origin.x) + f32::from(bounds.size.width)
    }

    pub(in crate::workspace) fn assert_close(label: &str, actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() <= 0.5,
            "{label}: expected {expected}, got {actual}"
        );
    }

    #[gpui::test]
    pub(in crate::workspace) fn left_sidebar_resize_hotzone_overlays_loaded_content(
        cx: &mut TestAppContext,
    ) {
        let total_width = 280.0;
        let resize_started = Rc::new(Cell::new(false));
        let (_, cx) = cx.add_window_view(|_, _| TestLeftSidebarChrome {
            total_width,
            resize_started: resize_started.clone(),
        });
        cx.simulate_resize(size(px(700.0), px(180.0)));
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });

        let frame = cx.debug_bounds("left-frame").expect("left frame bounds");
        let hotzone = cx
            .debug_bounds("left-hotzone")
            .expect("left hotzone bounds");
        assert_close("left frame width", f32::from(frame.size.width), total_width);
        assert_close(
            "left hotzone width",
            f32::from(hotzone.size.width),
            SIDEBAR_RESIZE_HOTZONE_WIDTH,
        );
        assert_close(
            "left hotzone ends before terminal content",
            right_edge(&hotzone),
            right_edge(&frame),
        );

        cx.simulate_mouse_down(
            Point::new(
                frame.origin.x + frame.size.width + px(0.5),
                frame.origin.y + px(20.0),
            ),
            MouseButton::Left,
            Modifiers::default(),
        );
        assert!(
            !resize_started.get(),
            "column zero must not start sidebar resize"
        );
        cx.simulate_mouse_move(
            Point::new(
                frame.origin.x + frame.size.width - px(3.0),
                frame.origin.y + px(20.0),
            ),
            None,
            Modifiers::default(),
        );
        assert_eq!(
            cx.update(|window, _cx| window.cursor_style_for_test()),
            CursorStyle::ResizeColumn,
            "hovering the left resize hotzone should apply the column-resize cursor"
        );
        cx.simulate_mouse_down(
            Point::new(
                frame.origin.x + frame.size.width - px(3.0),
                frame.origin.y + px(20.0),
            ),
            MouseButton::Left,
            Modifiers::default(),
        );
        assert!(
            resize_started.get(),
            "left resize hotzone should receive mouse down above loaded content"
        );
    }
}
