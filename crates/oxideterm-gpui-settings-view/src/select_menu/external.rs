use super::*;

use gpui::{Div, Stateful};
use oxideterm_settings::{IdeAgentMode, PluginMarketplaceSort};

#[derive(Clone, Copy, Default)]
pub struct ExternalSelectInputs;

#[derive(Clone, Copy)]
pub enum ExternalSelect {
    MarketplaceSort(PluginMarketplaceSort),
}

pub fn plugin_marketplace_sort_label(sort: PluginMarketplaceSort) -> &'static str {
    match sort {
        PluginMarketplaceSort::Name => "plugin.marketplace_sort_name",
        PluginMarketplaceSort::RecentUpdates => "plugin.marketplace_sort_updated",
        PluginMarketplaceSort::NewestListings => "plugin.marketplace_sort_newest",
    }
}

impl SettingsSelectMenu<'_> {
    pub(super) fn external_popup(
        &self,
        select: SettingsSelect,
        width: f32,
    ) -> Option<Stateful<Div>> {
        let settings = self.settings;
        match select {
            SettingsSelect::PluginMarketplaceSort => Some(
                self.external_options(
                    select_overlay_popup(self.tokens, width),
                    [
                        PluginMarketplaceSort::Name,
                        PluginMarketplaceSort::RecentUpdates,
                        PluginMarketplaceSort::NewestListings,
                    ]
                    .into_iter()
                    .map(|sort| {
                        (
                            self.i18n.t(plugin_marketplace_sort_label(sort)),
                            sort == settings.plugin_marketplace_sort,
                            ExternalSelect::MarketplaceSort(sort),
                        )
                    }),
                ),
            ),
            SettingsSelect::IdeAgentMode => {
                let mut popup = select_overlay_popup(self.tokens, width);
                for mode in [
                    IdeAgentMode::Ask,
                    IdeAgentMode::Enabled,
                    IdeAgentMode::Disabled,
                ] {
                    popup = popup.child(select_option_action(
                        select_option(
                            self.tokens,
                            ide_agent_label(mode, self.i18n),
                            mode == settings.ide.agent_mode,
                        ),
                        false,
                        false,
                        self.action(move |actions, _, window, cx| {
                            actions.send(SelectMenuRequest::Close, window, cx);
                            actions.send(
                                SelectMenuRequest::Edit(Box::new(move |settings| {
                                    settings.ide.agent_mode = mode
                                })),
                                window,
                                cx,
                            );
                            cx.stop_propagation();
                        }),
                    ));
                }
                Some(popup)
            }
            _ => None,
        }
    }

    fn external_options(
        &self,
        mut popup: Stateful<Div>,
        options: impl IntoIterator<Item = (String, bool, ExternalSelect)>,
    ) -> Stateful<Div> {
        for (label, selected, request) in options {
            popup = popup.child(select_option_action(
                select_option(self.tokens, label, selected),
                false,
                false,
                self.action(move |actions, _, window, cx| {
                    actions.send(SelectMenuRequest::Close, window, cx);
                    actions.send(SelectMenuRequest::External(request), window, cx);
                    cx.stop_propagation();
                }),
            ));
        }
        popup
    }
}
