// Copyright (C) 2026 AnalyseDeCircuit
// SPDX-License-Identifier: GPL-3.0-only

use super::super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::workspace) enum ActiveTabWindowModalKind {
    Ide,
    SettingsNavigationEditor,
    KeybindingReset,
    ManagedKey,
    PortablePassword,
    SessionManagerGroupManager,
    SessionManagerDelete,
    ForwardEdit,
    ForwardDelete,
    SftpEditor,
    SftpDialog,
    FileManagerDialog,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::workspace) struct ActiveTabWindowModalSnapshot {
    kind: ActiveTabWindowModalKind,
    phase: oxideterm_gpui_ui::motion::ExitPhase,
}

/// Identifies the top blocking portal that owns window keyboard input.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::workspace) enum ActiveWindowModalOwner {
    NewConnection,
    SftpPresentation,
    LocalShellLauncher,
    JumpServer,
    HostKeyChallenge,
    KeyboardInteractiveChallenge,
    SettingsReset {
        phase: oxideterm_gpui_ui::motion::ExitPhase,
    },
    CommandHistoryClear {
        phase: oxideterm_gpui_ui::motion::ExitPhase,
    },
    SettingsDataDirectory {
        phase: oxideterm_gpui_ui::motion::ExitPhase,
    },
    RemoteShellIntegration,
    TerminalTriggerQuickCommand,
    NodeDisconnect {
        phase: oxideterm_gpui_ui::motion::ExitPhase,
    },
    TabClose {
        phase: oxideterm_gpui_ui::motion::ExitPhase,
    },
    NativePluginConfirm {
        phase: oxideterm_gpui_ui::motion::ExitPhase,
    },
    TabRename,
    ArchiveCommand,
    SshTunnel,
    ActiveTabWindowModal {
        kind: ActiveTabWindowModalKind,
        phase: oxideterm_gpui_ui::motion::ExitPhase,
    },
    TerminalCastPlayer,
    ThemeEditor {
        phase: oxideterm_gpui_ui::motion::ExitPhase,
    },
    SettingsSshConfigImport {
        phase: oxideterm_gpui_ui::motion::ExitPhase,
    },
    TerminalCommandSpecsEditor,
    TerminalTriggerEditor,
    SemanticSchemeEditor,
    HighlightRuleEditor,
    PublicMcpClientEditor,
    QuickCommandsManager,
    OxideImport {
        phase: oxideterm_gpui_ui::motion::ExitPhase,
    },
    OxideExport {
        phase: oxideterm_gpui_ui::motion::ExitPhase,
    },
    BatchAdd {
        phase: oxideterm_gpui_ui::motion::ExitPhase,
    },
    CommandPalette,
    VersionMigration,
    Onboarding,
    LegalNotice {
        phase: oxideterm_gpui_ui::motion::ExitPhase,
    },
    NativeUpdateReleaseNotes {
        phase: oxideterm_gpui_ui::motion::ExitPhase,
    },
    Shortcuts,
    AppLockDialog,
    MermaidZoom,
}

#[derive(Clone, Copy)]
#[repr(u16)]
pub(super) enum DesktopPortal {
    Base,
    ConnectionForm,
    SftpPresentation,
    Launcher,
    FormDialogs,
    HostKeyChallenge,
    KeyboardInteractiveChallenge,
    SettingsReset,
    SettingsDataDirectory,
    RemoteShellIntegration,
    TerminalTriggerQuickCommand,
    NodeDisconnect,
    TabClose,
    NativePluginConfirm,
    TabRename,
    ArchiveCommand,
    ActiveTabWindowModal,
    TerminalCastPlayer,
    ThemeEditor,
    SettingsSshConfigImport,
    TerminalCommandSpecsEditor,
    TerminalTriggerEditor,
    SemanticSchemeEditor,
    HighlightRuleEditor,
    PublicMcpClientEditor,
    QuickCommandsManager,
    OxideImport,
    OxideExport,
    BatchAdd,
    CommandPalette,
    VersionMigration,
    LegalNotice,
    NativeUpdateReleaseNotes,
    Shortcuts,
    AppLockDialog,
    MermaidZoom,
}

impl ActiveWindowModalOwner {
    fn slot(self) -> DesktopPortal {
        match self {
            Self::NewConnection => DesktopPortal::ConnectionForm,
            Self::SftpPresentation => DesktopPortal::SftpPresentation,
            Self::LocalShellLauncher => DesktopPortal::Launcher,
            Self::JumpServer => DesktopPortal::FormDialogs,
            Self::HostKeyChallenge => DesktopPortal::HostKeyChallenge,
            Self::KeyboardInteractiveChallenge => DesktopPortal::KeyboardInteractiveChallenge,
            Self::SettingsReset { .. } => DesktopPortal::SettingsReset,
            // Shares the SettingsReset overlay slot; the two cannot be open
            // together.
            Self::CommandHistoryClear { .. } => DesktopPortal::SettingsReset,
            Self::SettingsDataDirectory { .. } => DesktopPortal::SettingsDataDirectory,
            Self::RemoteShellIntegration => DesktopPortal::RemoteShellIntegration,
            Self::TerminalTriggerQuickCommand => DesktopPortal::TerminalTriggerQuickCommand,
            Self::NodeDisconnect { .. } => DesktopPortal::NodeDisconnect,
            Self::TabClose { .. } => DesktopPortal::TabClose,
            Self::NativePluginConfirm { .. } => DesktopPortal::NativePluginConfirm,
            Self::TabRename => DesktopPortal::TabRename,
            Self::ArchiveCommand => DesktopPortal::ArchiveCommand,
            Self::SshTunnel => DesktopPortal::FormDialogs,
            Self::ActiveTabWindowModal { .. } => DesktopPortal::ActiveTabWindowModal,
            Self::TerminalCastPlayer => DesktopPortal::TerminalCastPlayer,
            Self::ThemeEditor { .. } => DesktopPortal::ThemeEditor,
            Self::SettingsSshConfigImport { .. } => DesktopPortal::SettingsSshConfigImport,
            Self::TerminalCommandSpecsEditor => DesktopPortal::TerminalCommandSpecsEditor,
            Self::TerminalTriggerEditor => DesktopPortal::TerminalTriggerEditor,
            Self::SemanticSchemeEditor => DesktopPortal::SemanticSchemeEditor,
            Self::HighlightRuleEditor => DesktopPortal::HighlightRuleEditor,
            Self::PublicMcpClientEditor => DesktopPortal::PublicMcpClientEditor,
            Self::QuickCommandsManager => DesktopPortal::QuickCommandsManager,
            Self::OxideImport { .. } => DesktopPortal::OxideImport,
            Self::OxideExport { .. } => DesktopPortal::OxideExport,
            Self::BatchAdd { .. } => DesktopPortal::BatchAdd,
            Self::CommandPalette => DesktopPortal::CommandPalette,
            Self::VersionMigration => DesktopPortal::VersionMigration,
            Self::Onboarding => DesktopPortal::Base,
            Self::LegalNotice { .. } => DesktopPortal::LegalNotice,
            Self::NativeUpdateReleaseNotes { .. } => DesktopPortal::NativeUpdateReleaseNotes,
            Self::Shortcuts => DesktopPortal::Shortcuts,
            Self::AppLockDialog => DesktopPortal::AppLockDialog,
            Self::MermaidZoom => DesktopPortal::MermaidZoom,
        }
    }

    pub(in crate::workspace) fn phase(self) -> oxideterm_gpui_ui::motion::ExitPhase {
        match self {
            Self::SettingsReset { phase }
            | Self::CommandHistoryClear { phase }
            | Self::SettingsDataDirectory { phase }
            | Self::NodeDisconnect { phase }
            | Self::TabClose { phase }
            | Self::NativePluginConfirm { phase }
            | Self::ActiveTabWindowModal { phase, .. }
            | Self::ThemeEditor { phase }
            | Self::SettingsSshConfigImport { phase }
            | Self::OxideImport { phase }
            | Self::OxideExport { phase }
            | Self::BatchAdd { phase }
            | Self::LegalNotice { phase }
            | Self::NativeUpdateReleaseNotes { phase } => phase,
            Self::NewConnection
            | Self::SftpPresentation
            | Self::LocalShellLauncher
            | Self::JumpServer
            | Self::HostKeyChallenge
            | Self::KeyboardInteractiveChallenge
            | Self::RemoteShellIntegration
            | Self::TerminalTriggerQuickCommand
            | Self::TabRename
            | Self::ArchiveCommand
            | Self::SshTunnel
            | Self::TerminalCastPlayer
            | Self::TerminalCommandSpecsEditor
            | Self::TerminalTriggerEditor
            | Self::SemanticSchemeEditor
            | Self::HighlightRuleEditor
            | Self::PublicMcpClientEditor
            | Self::QuickCommandsManager
            | Self::CommandPalette
            | Self::VersionMigration
            | Self::Onboarding
            | Self::Shortcuts
            | Self::AppLockDialog
            | Self::MermaidZoom => oxideterm_gpui_ui::motion::ExitPhase::Visible,
        }
    }

    fn allows_modal_ime(self) -> bool {
        matches!(
            self,
            Self::NewConnection
                | Self::JumpServer
                | Self::KeyboardInteractiveChallenge
                | Self::TabRename
                | Self::ActiveTabWindowModal { .. }
                | Self::TerminalCastPlayer
                | Self::ThemeEditor { .. }
                | Self::SettingsSshConfigImport { .. }
                | Self::TerminalCommandSpecsEditor
                | Self::TerminalTriggerEditor
                | Self::SemanticSchemeEditor
                | Self::HighlightRuleEditor
                | Self::QuickCommandsManager
                | Self::ArchiveCommand
                | Self::SshTunnel
                | Self::OxideImport { .. }
                | Self::OxideExport { .. }
                | Self::BatchAdd { .. }
                | Self::CommandPalette
                | Self::Shortcuts
                | Self::AppLockDialog
                | Self::Onboarding
        )
    }

    fn layer(self) -> oxideterm_gpui_shell::overlays::ModalLayer<Self> {
        oxideterm_gpui_shell::overlays::ModalLayer {
            owner: self,
            priority: self.slot() as u16,
            phase: self.phase(),
            editor: matches!(
                self,
                Self::ArchiveCommand
                    | Self::ActiveTabWindowModal {
                        kind: ActiveTabWindowModalKind::SftpEditor,
                        ..
                    }
            ),
        }
    }
    fn key_route(self, key: &str) -> oxideterm_gpui_shell::overlays::ModalKeyRoute<Self> {
        self.layer().key_route(key)
    }
}

/// Read-only inputs used to select the top blocking portal for a frame.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::workspace) struct ActiveWindowModalProjection {
    pub(in crate::workspace) new_connection_open: bool,
    pub(in crate::workspace) local_shell_launcher_open: bool,
    pub(in crate::workspace) sftp_presentation_open: bool,
    pub(in crate::workspace) jump_server_open: bool,
    pub(in crate::workspace) host_key_challenge_open: bool,
    pub(in crate::workspace) keyboard_interactive_challenge_open: bool,
    pub(in crate::workspace) overlay_confirm: Option<overlay::WorkspaceOverlayConfirmOwnerSnapshot>,
    pub(in crate::workspace) settings_data_directory_phase:
        Option<oxideterm_gpui_ui::motion::ExitPhase>,
    pub(in crate::workspace) remote_shell_integration_open: bool,
    pub(in crate::workspace) terminal_trigger_quick_command_open: bool,
    pub(in crate::workspace) tab_close_phase: Option<oxideterm_gpui_ui::motion::ExitPhase>,
    pub(in crate::workspace) native_plugin_phase: Option<oxideterm_gpui_ui::motion::ExitPhase>,
    pub(in crate::workspace) tab_rename_open: bool,
    pub(in crate::workspace) archive_command_open: bool,
    pub(in crate::workspace) ssh_tunnel_open: bool,
    pub(in crate::workspace) active_tab_modal: Option<ActiveTabWindowModalSnapshot>,
    pub(in crate::workspace) terminal_cast_player_open: bool,
    pub(in crate::workspace) theme_editor_phase: Option<oxideterm_gpui_ui::motion::ExitPhase>,
    pub(in crate::workspace) settings_ssh_import_phase:
        Option<oxideterm_gpui_ui::motion::ExitPhase>,
    pub(in crate::workspace) terminal_command_specs_editor_open: bool,
    pub(in crate::workspace) terminal_trigger_editor_open: bool,
    pub(in crate::workspace) semantic_scheme_editor_open: bool,
    pub(in crate::workspace) highlight_rule_editor_open: bool,
    pub(in crate::workspace) public_mcp_client_editor_open: bool,
    pub(in crate::workspace) quick_commands_manager_open: bool,
    pub(in crate::workspace) oxide_import_phase: Option<oxideterm_gpui_ui::motion::ExitPhase>,
    pub(in crate::workspace) oxide_export_phase: Option<oxideterm_gpui_ui::motion::ExitPhase>,
    pub(in crate::workspace) batch_add_phase: Option<oxideterm_gpui_ui::motion::ExitPhase>,
    pub(in crate::workspace) command_palette_open: bool,
    pub(in crate::workspace) version_migration_open: bool,
    pub(in crate::workspace) onboarding_open: bool,
    pub(in crate::workspace) shortcuts_open: bool,
    pub(in crate::workspace) app_lock_dialog_open: bool,
    pub(in crate::workspace) mermaid_zoom_open: bool,
}

impl ActiveWindowModalProjection {
    pub(in crate::workspace) fn top_owner(self) -> Option<ActiveWindowModalOwner> {
        let new_connection_owner = self
            .new_connection_open
            .then_some(ActiveWindowModalOwner::NewConnection);
        let local_shell_owner = self
            .local_shell_launcher_open
            .then_some(ActiveWindowModalOwner::LocalShellLauncher);
        let jump_server_owner = self
            .jump_server_open
            .then_some(ActiveWindowModalOwner::JumpServer);
        let host_key_owner = self
            .host_key_challenge_open
            .then_some(ActiveWindowModalOwner::HostKeyChallenge);
        let keyboard_interactive_owner = self
            .keyboard_interactive_challenge_open
            .then_some(ActiveWindowModalOwner::KeyboardInteractiveChallenge);
        let overlay_owner = self.overlay_confirm.map(|snapshot| match snapshot.kind {
            overlay::WorkspaceOverlayConfirmOwnerKind::CommandHistoryClear => {
                ActiveWindowModalOwner::CommandHistoryClear {
                    phase: snapshot.phase,
                }
            }
            overlay::WorkspaceOverlayConfirmOwnerKind::SettingsReset => {
                ActiveWindowModalOwner::SettingsReset {
                    phase: snapshot.phase,
                }
            }
            overlay::WorkspaceOverlayConfirmOwnerKind::LegalNotice => {
                ActiveWindowModalOwner::LegalNotice {
                    phase: snapshot.phase,
                }
            }
            overlay::WorkspaceOverlayConfirmOwnerKind::NativeUpdateReleaseNotes => {
                ActiveWindowModalOwner::NativeUpdateReleaseNotes {
                    phase: snapshot.phase,
                }
            }
            overlay::WorkspaceOverlayConfirmOwnerKind::NodeDisconnect => {
                ActiveWindowModalOwner::NodeDisconnect {
                    phase: snapshot.phase,
                }
            }
        });
        let tab_owner = self
            .tab_close_phase
            .map(|phase| ActiveWindowModalOwner::TabClose { phase });
        let settings_data_owner = self
            .settings_data_directory_phase
            .map(|phase| ActiveWindowModalOwner::SettingsDataDirectory { phase });
        let remote_shell_owner = self
            .remote_shell_integration_open
            .then_some(ActiveWindowModalOwner::RemoteShellIntegration);
        let terminal_trigger_owner = self
            .terminal_trigger_quick_command_open
            .then_some(ActiveWindowModalOwner::TerminalTriggerQuickCommand);
        let native_plugin_owner = self
            .native_plugin_phase
            .map(|phase| ActiveWindowModalOwner::NativePluginConfirm { phase });
        let tab_rename_owner = self
            .tab_rename_open
            .then_some(ActiveWindowModalOwner::TabRename);
        let archive_command_owner = self
            .archive_command_open
            .then_some(ActiveWindowModalOwner::ArchiveCommand);
        let ssh_tunnel_owner = self
            .ssh_tunnel_open
            .then_some(ActiveWindowModalOwner::SshTunnel);
        let active_tab_owner =
            self.active_tab_modal
                .map(|snapshot| ActiveWindowModalOwner::ActiveTabWindowModal {
                    kind: snapshot.kind,
                    phase: snapshot.phase,
                });
        let command_palette_owner = self
            .command_palette_open
            .then_some(ActiveWindowModalOwner::CommandPalette);
        let terminal_cast_owner = self
            .terminal_cast_player_open
            .then_some(ActiveWindowModalOwner::TerminalCastPlayer);
        let theme_editor_owner = self
            .theme_editor_phase
            .map(|phase| ActiveWindowModalOwner::ThemeEditor { phase });
        let ssh_import_owner = self
            .settings_ssh_import_phase
            .map(|phase| ActiveWindowModalOwner::SettingsSshConfigImport { phase });
        let command_specs_owner = self
            .terminal_command_specs_editor_open
            .then_some(ActiveWindowModalOwner::TerminalCommandSpecsEditor);
        let terminal_trigger_editor_owner = self
            .terminal_trigger_editor_open
            .then_some(ActiveWindowModalOwner::TerminalTriggerEditor);
        let semantic_scheme_owner = self
            .semantic_scheme_editor_open
            .then_some(ActiveWindowModalOwner::SemanticSchemeEditor);
        let highlight_rule_owner = self
            .highlight_rule_editor_open
            .then_some(ActiveWindowModalOwner::HighlightRuleEditor);
        let public_mcp_client_owner = self
            .public_mcp_client_editor_open
            .then_some(ActiveWindowModalOwner::PublicMcpClientEditor);
        let quick_commands_manager_owner = self
            .quick_commands_manager_open
            .then_some(ActiveWindowModalOwner::QuickCommandsManager);
        let oxide_import_owner = self
            .oxide_import_phase
            .map(|phase| ActiveWindowModalOwner::OxideImport { phase });
        let oxide_export_owner = self
            .oxide_export_phase
            .map(|phase| ActiveWindowModalOwner::OxideExport { phase });
        let batch_add_owner = self
            .batch_add_phase
            .map(|phase| ActiveWindowModalOwner::BatchAdd { phase });
        let version_migration_owner = self
            .version_migration_open
            .then_some(ActiveWindowModalOwner::VersionMigration);
        let onboarding_owner = (self.onboarding_open && !self.version_migration_open)
            .then_some(ActiveWindowModalOwner::Onboarding);
        let shortcuts_owner = self
            .shortcuts_open
            .then_some(ActiveWindowModalOwner::Shortcuts);
        let app_lock_owner = self
            .app_lock_dialog_open
            .then_some(ActiveWindowModalOwner::AppLockDialog);
        let mermaid_owner = self
            .mermaid_zoom_open
            .then_some(ActiveWindowModalOwner::MermaidZoom);

        // Toasts, select popovers, context menus, drag previews, return
        // handoffs, and the broadcast menu are excluded.
        // They are transient nonblocking layers and keep their own focused
        // input or Escape handling instead of consuming every window key.
        oxideterm_gpui_shell::overlays::top_blocking(
            [
                new_connection_owner,
                self.sftp_presentation_open
                    .then_some(ActiveWindowModalOwner::SftpPresentation),
                local_shell_owner,
                jump_server_owner,
                host_key_owner,
                keyboard_interactive_owner,
                overlay_owner,
                settings_data_owner,
                remote_shell_owner,
                terminal_trigger_owner,
                tab_owner,
                native_plugin_owner,
                tab_rename_owner,
                archive_command_owner,
                ssh_tunnel_owner,
                active_tab_owner,
                terminal_cast_owner,
                theme_editor_owner,
                ssh_import_owner,
                command_specs_owner,
                terminal_trigger_editor_owner,
                semantic_scheme_owner,
                highlight_rule_owner,
                public_mcp_client_owner,
                quick_commands_manager_owner,
                oxide_import_owner,
                oxide_export_owner,
                batch_add_owner,
                command_palette_owner,
                version_migration_owner,
                onboarding_owner,
                shortcuts_owner,
                app_lock_owner,
                mermaid_owner,
            ]
            .into_iter()
            .flatten()
            .map(ActiveWindowModalOwner::layer),
        )
        .map(|layer| layer.owner)
    }
}

impl WorkspaceApp {
    pub(in crate::workspace) fn ide_modal_owns_input(&self, cx: &App) -> bool {
        matches!(
            self.active_window_modal_owner(cx),
            Some(ActiveWindowModalOwner::ActiveTabWindowModal {
                kind: ActiveTabWindowModalKind::Ide,
                ..
            })
        )
    }

    pub(in crate::workspace) fn active_window_modal_owner(
        &self,
        cx: &App,
    ) -> Option<ActiveWindowModalOwner> {
        let connection_form = self.connection_form_state(cx);
        let new_connection_open = connection_form.form.is_some()
            || self.plugin_entity.read(cx).connections.form.is_some();
        let jump_server_open = connection_form
            .form
            .as_ref()
            .is_some_and(|form| form.jump_server_form.is_some());
        let settings_chrome = &self.settings_views.window_chrome.read(cx).state;
        let native_plugin_phase = {
            let plugins = self.plugin_entity.read(cx);
            plugins
                .confirm_dialog()
                .is_some()
                .then_some(plugins.confirm_phase())
        };
        let (oxide_import_phase, oxide_export_phase, batch_add_phase) = {
            let session_manager = self.connections.session_manager.read(cx);
            (
                session_manager
                    .oxide_import_dialog
                    .as_ref()
                    .map(|dialog| dialog.presence.phase()),
                session_manager
                    .oxide_export_dialog
                    .as_ref()
                    .map(|dialog| dialog.presence.phase()),
                session_manager
                    .batch_add
                    .as_ref()
                    .map(|dialog| dialog.presence.phase()),
            )
        };
        ActiveWindowModalProjection {
            new_connection_open,
            local_shell_launcher_open: self.local_shell_launcher_open,
            sftp_presentation_open: self.sftp_presentation_request.is_some(),
            jump_server_open,
            host_key_challenge_open: self.connections.flow.read(cx).has_host_key_challenge(),
            keyboard_interactive_challenge_open: self
                .connections
                .flow
                .read(cx)
                .has_keyboard_interactive_challenge(),
            overlay_confirm: self.overlay.read(cx).confirm_owner_snapshot(),
            settings_data_directory_phase: settings_chrome.data_directory,
            remote_shell_integration_open: self
                .workspace_runtime
                .read(cx)
                .remote_shell_integration_confirm_open(),
            terminal_trigger_quick_command_open: self.terminal_trigger_quick_command_pending(),
            tab_close_phase: self
                .tab_host
                .read(cx)
                .close_confirm_phase()
                .filter(|_| self.tab_host.read(cx).detached_close_dialog().is_none()),
            native_plugin_phase,
            tab_rename_open: self.tab_rename_dialog.is_some(),
            archive_command_open: self.archive_command.is_some(),
            ssh_tunnel_open: self.ssh_tunnels.form.is_some(),
            active_tab_modal: self.active_tab_window_modal_owner(cx),
            terminal_cast_player_open: self.terminal.read(cx).cast_player_open(),
            theme_editor_phase: settings_chrome.theme_editor,
            settings_ssh_import_phase: settings_chrome.ssh_import,
            terminal_command_specs_editor_open: settings_chrome.command_specs,
            terminal_trigger_editor_open: settings_chrome.terminal_trigger_editor,
            semantic_scheme_editor_open: settings_chrome.semantic_scheme_editor
                && self
                    .settings_store
                    .settings()
                    .terminal
                    .active_custom_semantic_scheme()
                    .is_some(),
            highlight_rule_editor_open: settings_chrome.highlight_rule_editor_index.is_some_and(
                |index| {
                    index
                        < self
                            .settings_store
                            .settings()
                            .terminal
                            .effective_highlight_rules()
                            .len()
                },
            ),
            public_mcp_client_editor_open: settings_chrome
                .public_mcp_client
                .as_deref()
                .is_some_and(|client_ref| {
                    self.public_mcp
                        .clients()
                        .iter()
                        .any(|client| client.client_ref.as_str() == client_ref)
                }),
            quick_commands_manager_open: self.terminal.read(cx).quick_commands.manager_open(),
            oxide_import_phase,
            oxide_export_phase,
            batch_add_phase,
            command_palette_open: self.command_palette.read(cx).is_open(),
            version_migration_open: self.version_migration.open,
            onboarding_open: self.onboarding.open
                && (!self.onboarding.disclaimer_accepted
                    || self
                        .active_content_tab(cx)
                        .is_some_and(|tab| tab.kind == TabKind::Onboarding)),
            shortcuts_open: self.shortcuts_modal.open,
            app_lock_dialog_open: self.app_lock.dialog.is_some(),
            mermaid_zoom_open: self.mermaid_zoom.as_ref().is_some_and(|state| {
                self.window_registry
                    .handle_for_role(window_registry::WindowRole::Main)
                    .is_some_and(|handle| handle.window_id() == state.window_id)
            }),
        }
        .top_owner()
    }

    fn active_tab_window_modal_owner(&self, cx: &App) -> Option<ActiveTabWindowModalSnapshot> {
        let visible = oxideterm_gpui_ui::motion::ExitPhase::Visible;
        // Match the root portal order before consulting the active tab.
        if self.session_manager_sidebar_visible()
            && self
                .active_content_tab(cx)
                .is_none_or(|tab| tab.kind != TabKind::SessionManager)
            && let Some(modal) = self.session_manager_modal_owner(cx)
        {
            return Some(modal);
        }
        if let Some(sftp) = self.embedded_sftp_sidebar_dialog_view(cx) {
            return Some(ActiveTabWindowModalSnapshot {
                kind: if sftp.preview_text_editor_visible() {
                    ActiveTabWindowModalKind::SftpEditor
                } else {
                    ActiveTabWindowModalKind::SftpDialog
                },
                phase: sftp.dialog_phase(),
            });
        }
        if self
            .active_ide_surface(cx)
            .is_some_and(|surface| surface.read(cx).has_modal())
        {
            return Some(ActiveTabWindowModalSnapshot {
                kind: ActiveTabWindowModalKind::Ide,
                phase: visible,
            });
        }
        let active_tab = self.active_content_tab(cx)?;
        match active_tab.kind {
            TabKind::Settings => {
                let settings = &self.settings_views.window_chrome.read(cx).state;
                if let Some(phase) = settings.portable_password {
                    Some(ActiveTabWindowModalSnapshot {
                        kind: ActiveTabWindowModalKind::PortablePassword,
                        phase,
                    })
                } else if let Some(phase) = settings.managed_key {
                    Some(ActiveTabWindowModalSnapshot {
                        kind: ActiveTabWindowModalKind::ManagedKey,
                        phase,
                    })
                } else if let Some(phase) = settings.keybinding_reset {
                    Some(ActiveTabWindowModalSnapshot {
                        kind: ActiveTabWindowModalKind::KeybindingReset,
                        phase,
                    })
                } else if settings.navigation_editor {
                    Some(ActiveTabWindowModalSnapshot {
                        kind: ActiveTabWindowModalKind::SettingsNavigationEditor,
                        phase: visible,
                    })
                } else {
                    None
                }
            }
            TabKind::SessionManager => self.session_manager_modal_owner(cx),
            TabKind::Forwards => {
                let forwarding = self.forwarding.read(cx).page_for(active_tab.id, cx)?;
                if forwarding.delete_confirm_open() {
                    Some(ActiveTabWindowModalSnapshot {
                        kind: ActiveTabWindowModalKind::ForwardDelete,
                        phase: visible,
                    })
                } else if forwarding.edit_form_open() {
                    Some(ActiveTabWindowModalSnapshot {
                        kind: ActiveTabWindowModalKind::ForwardEdit,
                        phase: forwarding.edit_form_phase(),
                    })
                } else {
                    None
                }
            }
            TabKind::Sftp => {
                let _scope = self.enter_sftp_surface(sftp::SftpSurfaceId::Tab(active_tab.id));
                let sftp = self.sftp_view().read(cx);
                sftp.dialog_is_open().then(|| ActiveTabWindowModalSnapshot {
                    kind: if sftp.preview_text_editor_visible() {
                        ActiveTabWindowModalKind::SftpEditor
                    } else {
                        ActiveTabWindowModalKind::SftpDialog
                    },
                    phase: sftp.dialog_phase(),
                })
            }
            TabKind::FileManager => self.file_manager.read(cx).dialog.is_some().then_some(
                ActiveTabWindowModalSnapshot {
                    kind: ActiveTabWindowModalKind::FileManagerDialog,
                    phase: visible,
                },
            ),
            _ => None,
        }
    }

    fn session_manager_modal_owner(&self, cx: &App) -> Option<ActiveTabWindowModalSnapshot> {
        let manager = self.connections.session_manager.read(cx);
        let kind = if manager.delete_confirm.is_some() {
            ActiveTabWindowModalKind::SessionManagerDelete
        } else if manager.show_group_manager {
            ActiveTabWindowModalKind::SessionManagerGroupManager
        } else {
            return None;
        };
        Some(ActiveTabWindowModalSnapshot {
            kind,
            phase: oxideterm_gpui_ui::motion::ExitPhase::Visible,
        })
    }

    /// Routes the key only to the top rendered modal and always consumes it so
    /// background inputs, terminals, and shortcuts cannot observe it.
    pub(in crate::workspace) fn capture_active_window_modal_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(owner) = self.active_window_modal_owner(cx) else {
            return false;
        };
        if matches!(
            owner,
            ActiveWindowModalOwner::ActiveTabWindowModal {
                kind: ActiveTabWindowModalKind::SftpEditor,
                ..
            }
        ) && owner.phase() == oxideterm_gpui_ui::motion::ExitPhase::Visible
            && self.handle_sftp_editor_search_key(event, window, cx)
        {
            return true;
        }
        if matches!(
            owner,
            ActiveWindowModalOwner::ActiveTabWindowModal {
                kind: ActiveTabWindowModalKind::Ide,
                ..
            }
        ) {
            return self.active_ide_surface(cx).is_some_and(|surface| {
                surface.update(cx, |surface, cx| {
                    surface.handle_modal_key(event, window, cx)
                        || !surface.focus_handle(cx).contains_focused(window, cx)
                })
            });
        }
        // Exiting search dialogs still own input until their backdrop is removed.
        // Route only their reopen shortcut; do not start a new IME composition.
        if owner == ActiveWindowModalOwner::CommandPalette
            && self.command_palette.read(cx).is_closing()
        {
            self.handle_command_palette_key(event, window, cx);
            return true;
        }
        if owner == ActiveWindowModalOwner::Shortcuts
            && self.shortcuts_modal.presence.phase()
                == oxideterm_gpui_ui::motion::ExitPhase::Exiting
        {
            self.handle_shortcuts_modal_key(event, cx);
            return true;
        }
        if owner == ActiveWindowModalOwner::QuickCommandsManager
            && self.quick_command_text_editor_focused(window, cx)
            && !matches!(event.keystroke.key.as_str(), "escape" | "tab")
        {
            return false;
        }
        if owner.phase() == oxideterm_gpui_ui::motion::ExitPhase::Visible
            && matches!(owner, ActiveWindowModalOwner::BatchAdd { .. })
            && self.batch_add_text_editor_focused(window, cx)
            && !matches!(event.keystroke.key.as_str(), "escape" | "tab")
        {
            // The focused template or data editor owns document keys; Escape
            // and tab stay on the modal route so the dialog can close or cycle.
            return false;
        }
        if owner == ActiveWindowModalOwner::NewConnection
            && self.plugin_entity.read(cx).connections.form.is_some()
            && event.keystroke.key != "escape"
            && self
                .plugin_ui_state(cx)
                .focused_text_area_context(window, cx)
                .is_some_and(|context| context.surface_kind == "connectionForm")
        {
            return false;
        }
        let route = owner.key_route(event.keystroke.key.as_str());
        if route.dispatch_owner.is_some() && owner.allows_modal_ime() {
            if self.defer_active_ime_key(&event.keystroke, window, cx) {
                window.focus(&self.focus_handle, cx);
                // The root keeps background routing blocked while the top modal
                // receives committed text through the platform input pipeline.
                return false;
            }
            if self.handle_active_text_input_edit_shortcut(&event.keystroke, cx)
                || self.handle_active_text_input_delete_selection(&event.keystroke, cx)
                || self.handle_active_text_input_newline(&event.keystroke, cx)
                || self.handle_active_text_input_transpose(&event.keystroke, cx)
                || self.handle_active_text_input_navigation(&event.keystroke, cx)
            {
                // Editable controls inside the top modal own mutation and
                // navigation keys before modal-level Escape/Enter handling.
                return true;
            }
        }
        let Some(owner) = route.dispatch_owner else {
            if route.consumes_key() {
                return true;
            }
            // A document editor may yield only into its own focused subtree.
            return !match owner {
                ActiveWindowModalOwner::ArchiveCommand => self
                    .archive_command
                    .as_ref()
                    .is_some_and(|p| p.editor.focus_handle(cx).contains_focused(window, cx)),
                ActiveWindowModalOwner::ActiveTabWindowModal {
                    kind: ActiveTabWindowModalKind::SftpEditor,
                    ..
                } => self
                    .embedded_sftp_sidebar_dialog_view(cx)
                    .unwrap_or_else(|| self.sftp_view().read(cx))
                    .preview_editor
                    .as_ref()
                    .is_some_and(|e| e.focus_handle(cx).contains_focused(window, cx)),
                _ => false,
            };
        };
        match owner {
            ActiveWindowModalOwner::NewConnection | ActiveWindowModalOwner::JumpServer => {
                if self.plugin_entity.read(cx).connections.form.is_some() {
                    if event.keystroke.key == "escape" {
                        self.close_plugin_connection_form(cx);
                    }
                } else {
                    let _ = self.handle_new_connection_key(event, window, cx);
                }
            }
            ActiveWindowModalOwner::SftpPresentation => {
                if event.keystroke.key == "escape" {
                    self.sftp_presentation_request = None;
                    cx.notify();
                }
            }
            ActiveWindowModalOwner::LocalShellLauncher => {
                let _ = self.handle_local_shell_launcher_key(event, window, cx);
            }
            ActiveWindowModalOwner::HostKeyChallenge => {
                if event.keystroke.key.as_str() == "escape" {
                    self.cancel_host_key_challenge(cx);
                }
            }
            ActiveWindowModalOwner::KeyboardInteractiveChallenge => {
                let _ = self.handle_keyboard_interactive_key(event, window, cx);
            }
            ActiveWindowModalOwner::SettingsReset { .. }
            | ActiveWindowModalOwner::CommandHistoryClear { .. } => {
                let _ = self.handle_settings_reset_confirm_key(event, cx);
            }
            ActiveWindowModalOwner::SettingsDataDirectory { .. } => {
                let _ = self.handle_settings_data_directory_confirm_key(event, cx);
            }
            ActiveWindowModalOwner::RemoteShellIntegration => {
                let _ = self.handle_remote_shell_integration_confirm_key(event, cx);
            }
            ActiveWindowModalOwner::ArchiveCommand => {
                if event.keystroke.key == "escape" {
                    self.close_archive_command(window, cx);
                }
            }
            ActiveWindowModalOwner::SshTunnel => {
                let _ = self.handle_new_connection_key(event, window, cx);
            }
            ActiveWindowModalOwner::TerminalTriggerQuickCommand => {
                let _ = self.handle_terminal_trigger_quick_command_key(event, cx);
            }
            ActiveWindowModalOwner::NodeDisconnect { .. } => {
                let _ = self.handle_node_disconnect_confirm_key(event, window, cx);
            }
            ActiveWindowModalOwner::TabClose { .. } => {
                let _ = self.handle_tab_close_confirm_key(event, window, cx);
            }
            ActiveWindowModalOwner::NativePluginConfirm { .. } => {
                let _ = self.handle_native_plugin_confirm_key(event, cx);
            }
            ActiveWindowModalOwner::TabRename => {
                let _ = self.handle_tab_rename_dialog_key(event, window, cx);
            }
            ActiveWindowModalOwner::ActiveTabWindowModal { kind, .. } => {
                let _ = self.handle_active_tab_window_modal_key(kind, event, window, cx);
            }
            ActiveWindowModalOwner::TerminalCastPlayer => {
                if self.terminal.read(cx).cast_search_focused() {
                    self.handle_terminal_cast_search_key(event, cx);
                } else if event.keystroke.key.as_str() == "escape" {
                    self.close_terminal_cast_player(cx);
                }
            }
            ActiveWindowModalOwner::ThemeEditor { .. } => {
                if event.keystroke.key.as_str() == "escape" {
                    self.close_theme_editor(cx);
                }
            }
            ActiveWindowModalOwner::SettingsSshConfigImport { .. } => {
                if event.keystroke.key.as_str() == "escape" {
                    self.close_settings_ssh_config_import_dialog(cx);
                }
            }
            ActiveWindowModalOwner::TerminalCommandSpecsEditor => {
                if event.keystroke.key.as_str() == "escape" {
                    self.close_terminal_command_specs_editor(cx);
                }
            }
            ActiveWindowModalOwner::TerminalTriggerEditor => {
                if event.keystroke.key.as_str() == "escape" {
                    if self
                        .settings_workspace
                        .read(cx)
                        .terminal_triggers
                        .scope_picker_open
                    {
                        self.close_terminal_trigger_scope_picker(cx);
                    } else {
                        self.close_terminal_trigger_editor(cx);
                    }
                }
            }
            ActiveWindowModalOwner::SemanticSchemeEditor => {
                if event.keystroke.key.as_str() == "escape" {
                    self.close_semantic_scheme_editor(cx);
                }
            }
            ActiveWindowModalOwner::HighlightRuleEditor => {
                if event.keystroke.key.as_str() == "escape" {
                    self.close_highlight_rule_editor(cx);
                }
            }
            ActiveWindowModalOwner::PublicMcpClientEditor => {
                if event.keystroke.key.as_str() == "escape" {
                    self.close_public_mcp_client_editor(cx);
                }
            }
            ActiveWindowModalOwner::QuickCommandsManager => {
                if self
                    .terminal
                    .read(cx)
                    .quick_commands
                    .category_delete_pending()
                {
                    match event.keystroke.key.as_str() {
                        "escape" => {
                            self.cancel_quick_command_category_delete(cx);
                        }
                        "enter" => {
                            self.confirm_quick_command_category_delete(cx);
                        }
                        _ => {}
                    }
                } else if self
                    .terminal
                    .read(cx)
                    .quick_commands
                    .focused_input()
                    .is_some()
                {
                    self.handle_quick_commands_key(event, window, cx);
                } else if event.keystroke.key.as_str() == "escape" {
                    self.close_quick_commands_manager(cx);
                }
            }
            ActiveWindowModalOwner::OxideImport { .. } => {
                let _ = self.handle_oxide_import_modal_key(event, cx);
            }
            ActiveWindowModalOwner::OxideExport { .. } => {
                let _ = self.handle_oxide_export_modal_key(event, cx);
            }
            ActiveWindowModalOwner::BatchAdd { .. } => {
                if event.keystroke.key.as_str() == "escape" {
                    // Esc cancels inline naming, then the dropdowns, then the dialog.
                    let consumed =
                        self.connections
                            .session_manager
                            .update(cx, |session_manager, cx| {
                                let Some(dialog) = session_manager.batch_add.as_mut() else {
                                    return false;
                                };
                                if dialog.renaming_id.is_some() || dialog.new_template_naming {
                                    dialog.renaming_id = None;
                                    dialog.new_template_naming = false;
                                    dialog.rename_draft.clear();
                                    cx.notify();
                                    return true;
                                }
                                let open = dialog.template_menu_open || dialog.key_menu_open;
                                if open {
                                    dialog.template_menu_open = false;
                                    dialog.key_menu_open = false;
                                    cx.notify();
                                }
                                open
                            });
                    if !consumed {
                        self.begin_batch_add_dialog_exit(cx);
                    }
                }
            }
            ActiveWindowModalOwner::CommandPalette => {
                self.handle_command_palette_key(event, window, cx);
            }
            ActiveWindowModalOwner::VersionMigration => {
                let _ = self.handle_version_migration_key(event, cx);
            }
            ActiveWindowModalOwner::Onboarding => {
                let _ = self.handle_onboarding_key(event, cx);
            }
            ActiveWindowModalOwner::LegalNotice { .. } => {
                let _ = self.handle_help_legal_notice_key(event, cx);
            }
            ActiveWindowModalOwner::NativeUpdateReleaseNotes { .. } => {
                let _ = self.handle_native_update_release_notes_key(event, cx);
            }
            ActiveWindowModalOwner::Shortcuts => {
                self.handle_shortcuts_modal_key(event, cx);
            }
            ActiveWindowModalOwner::AppLockDialog => {
                let _ = self.handle_app_lock_dialog_key(event, cx);
            }
            ActiveWindowModalOwner::MermaidZoom => {
                if event.keystroke.key.as_str() == "escape" {
                    self.mermaid_zoom = None;
                    cx.notify();
                }
            }
        }
        route.consumes_key()
    }

    fn handle_active_tab_window_modal_key(
        &mut self,
        kind: ActiveTabWindowModalKind,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match kind {
            ActiveTabWindowModalKind::Ide => self.active_ide_surface(cx).is_some_and(|surface| {
                surface.update(cx, |surface, cx| {
                    surface.handle_modal_key(event, window, cx)
                })
            }),
            ActiveTabWindowModalKind::PortablePassword => {
                if event.keystroke.key.as_str() == "escape" {
                    self.close_portable_password_change_dialog(cx);
                }
                true
            }
            ActiveTabWindowModalKind::ManagedKey => {
                if event.keystroke.key.as_str() == "escape" {
                    self.close_managed_key_dialog(cx);
                }
                true
            }
            ActiveTabWindowModalKind::KeybindingReset => {
                self.handle_keybinding_reset_confirm_key(event, cx)
            }
            ActiveTabWindowModalKind::SettingsNavigationEditor => {
                if event.keystroke.key.as_str() == "escape" {
                    self.close_settings_navigation_editor(cx);
                }
                true
            }
            ActiveTabWindowModalKind::SessionManagerGroupManager => {
                if self.handle_session_manager_basic_dialog_footer_key(event, cx) {
                    return true;
                }
                if event.keystroke.key.as_str() == "escape" {
                    if self
                        .connections
                        .session_manager
                        .read(cx)
                        .row_action_menu
                        .is_some()
                    {
                        self.close_session_row_menus(cx);
                    } else {
                        self.close_session_group_manager(cx);
                    }
                }
                true
            }
            ActiveTabWindowModalKind::SessionManagerDelete => {
                self.handle_session_manager_delete_confirm_key(event, cx)
            }
            ActiveTabWindowModalKind::ForwardEdit => self.handle_forward_edit_modal_key(event, cx),
            ActiveTabWindowModalKind::ForwardDelete => {
                self.handle_forward_delete_confirm_key(event, cx)
            }
            ActiveTabWindowModalKind::SftpEditor | ActiveTabWindowModalKind::SftpDialog => {
                self.handle_sftp_key(event, window, cx)
            }
            ActiveTabWindowModalKind::FileManagerDialog => self.handle_file_manager_key(event, cx),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VISIBLE: oxideterm_gpui_ui::motion::ExitPhase =
        oxideterm_gpui_ui::motion::ExitPhase::Visible;
    const EXITING: oxideterm_gpui_ui::motion::ExitPhase =
        oxideterm_gpui_ui::motion::ExitPhase::Exiting;

    fn settings_reset() -> overlay::WorkspaceOverlayConfirmOwnerSnapshot {
        overlay::WorkspaceOverlayConfirmOwnerSnapshot {
            kind: overlay::WorkspaceOverlayConfirmOwnerKind::SettingsReset,
            phase: VISIBLE,
        }
    }

    #[test]
    fn later_blocking_portals_win_across_the_complete_root_stack() {
        let projection = ActiveWindowModalProjection {
            new_connection_open: true,
            keyboard_interactive_challenge_open: true,
            settings_data_directory_phase: Some(VISIBLE),
            native_plugin_phase: Some(VISIBLE),
            active_tab_modal: Some(ActiveTabWindowModalSnapshot {
                kind: ActiveTabWindowModalKind::ForwardDelete,
                phase: VISIBLE,
            }),
            terminal_cast_player_open: true,
            theme_editor_phase: Some(VISIBLE),
            settings_ssh_import_phase: Some(VISIBLE),
            oxide_export_phase: Some(VISIBLE),
            command_palette_open: true,
            ..Default::default()
        };
        assert_eq!(
            projection.top_owner(),
            Some(ActiveWindowModalOwner::CommandPalette)
        );
    }

    #[test]
    fn exiting_top_owner_remains_the_only_owner_until_unmounted() {
        let projection = ActiveWindowModalProjection {
            overlay_confirm: Some(settings_reset()),
            tab_close_phase: Some(EXITING),
            ..Default::default()
        };
        let owner = projection.top_owner().expect("top modal owner");
        assert_eq!(owner, ActiveWindowModalOwner::TabClose { phase: EXITING });
        let route = owner.key_route("enter");
        assert!(route.consumes_key());
        assert_eq!(route.dispatch_owner, None);
    }

    #[test]
    fn exiting_active_tab_modal_blocks_lower_confirm_without_dispatching() {
        let projection = ActiveWindowModalProjection {
            overlay_confirm: Some(settings_reset()),
            active_tab_modal: Some(ActiveTabWindowModalSnapshot {
                kind: ActiveTabWindowModalKind::ForwardEdit,
                phase: EXITING,
            }),
            ..Default::default()
        };
        let owner = projection.top_owner().expect("active tab modal owner");
        assert_eq!(
            owner,
            ActiveWindowModalOwner::ActiveTabWindowModal {
                kind: ActiveTabWindowModalKind::ForwardEdit,
                phase: EXITING,
            }
        );
        let route = owner.key_route("escape");
        assert!(route.consumes_key());
        assert_eq!(route.dispatch_owner, None);
    }

    #[test]
    fn sftp_editor_yields_document_keys_only_while_visible() {
        let visible_owner = ActiveWindowModalOwner::ActiveTabWindowModal {
            kind: ActiveTabWindowModalKind::SftpEditor,
            phase: VISIBLE,
        };

        for key in ["enter", "backspace", "left", "tab", "x"] {
            let route = visible_owner.key_route(key);
            assert!(!route.consumes_key(), "{key} must reach the focused editor");
            assert_eq!(route.dispatch_owner, None);
        }
        let escape = visible_owner.key_route("escape");
        assert!(escape.consumes_key());
        assert_eq!(escape.dispatch_owner, Some(visible_owner));

        let exiting_owner = ActiveWindowModalOwner::ActiveTabWindowModal {
            kind: ActiveTabWindowModalKind::SftpEditor,
            phase: EXITING,
        };
        let exiting_key = exiting_owner.key_route("x");
        assert!(exiting_key.consumes_key());
        assert_eq!(exiting_key.dispatch_owner, None);
    }

    #[test]
    fn settings_editor_modals_allow_ime_and_capture_escape_above_command_specs() {
        for (projection, expected) in [
            (
                ActiveWindowModalProjection {
                    terminal_command_specs_editor_open: true,
                    terminal_trigger_editor_open: true,
                    ..Default::default()
                },
                ActiveWindowModalOwner::TerminalTriggerEditor,
            ),
            (
                ActiveWindowModalProjection {
                    terminal_trigger_editor_open: true,
                    semantic_scheme_editor_open: true,
                    ..Default::default()
                },
                ActiveWindowModalOwner::SemanticSchemeEditor,
            ),
            (
                ActiveWindowModalProjection {
                    semantic_scheme_editor_open: true,
                    highlight_rule_editor_open: true,
                    ..Default::default()
                },
                ActiveWindowModalOwner::HighlightRuleEditor,
            ),
            (
                ActiveWindowModalProjection {
                    highlight_rule_editor_open: true,
                    public_mcp_client_editor_open: true,
                    ..Default::default()
                },
                ActiveWindowModalOwner::PublicMcpClientEditor,
            ),
        ] {
            let owner = projection.top_owner().expect("settings modal owner");
            assert_eq!(owner, expected);
            if matches!(
                owner,
                ActiveWindowModalOwner::TerminalTriggerEditor
                    | ActiveWindowModalOwner::SemanticSchemeEditor
                    | ActiveWindowModalOwner::HighlightRuleEditor
            ) {
                assert!(owner.allows_modal_ime());
            } else {
                assert!(!owner.allows_modal_ime());
            }
            let escape = owner.key_route("escape");
            assert!(escape.consumes_key());
            assert_eq!(escape.dispatch_owner, Some(owner));
        }
    }
}
