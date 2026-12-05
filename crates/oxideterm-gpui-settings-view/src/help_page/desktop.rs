use super::*;
use crate::entity::SettingsWorkspaceEntity;
use gpui::Entity;

pub struct HelpPage<'a> {
    pub controls: SettingsControls<'a>,
    pub state: &'a Entity<SettingsWorkspaceEntity>,
    pub year: &'a str,
    pub dispatch: Rc<dyn Fn(HelpRequest, &mut App)>,
}

impl<'a> Deref for HelpPage<'a> {
    type Target = SettingsControls<'a>;

    fn deref(&self) -> &Self::Target {
        &self.controls
    }
}

impl HelpPage<'_> {
    pub fn render(&self, section: SettingsSectionId, cx: &App) -> AnyElement {
        let page = HelpPresentation {
            controls: self.controls.clone(),
            year: self.year,
            dispatch: self.dispatch.clone(),
        };
        match section {
            SettingsSectionId::HelpVersion => {
                let portable_install = self.resolved_help_portable_mode(cx);
                page.help_version_card(portable_install, None, cx)
            }
            SettingsSectionId::HelpDiagnostics => page.help_diagnostics_card(true, cx),
            _ => page.section(section, cx),
        }
    }

    fn resolved_help_portable_mode(&self, cx: &App) -> bool {
        let workspace = self.state.read(cx);
        workspace
            .portable_status_snapshot()
            .status
            .as_ref()
            .map(|status| status.is_portable)
            .unwrap_or_else(|| workspace.native_update_is_portable())
    }
}
