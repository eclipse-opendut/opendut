use std::sync::Arc;
use leptos::prelude::*;
use opendut_lea_components::{SelectionOption, UserSelect};
use opendut_lea_components::tooltip::{Tooltip, TooltipContent};
use crate::viper_sources::configurator::types::UserViperSourceConfiguration;

#[component]
pub fn ViperSourceKindSelect(user_source_descriptor: RwSignal<UserViperSourceConfiguration>) -> impl IntoView {

    let (getter, setter) = create_slice(user_source_descriptor,
        |config| {
            Clone::clone(&config.kind)
        },
        |config, input| {
            config.kind = input;
        }
    );

    let options = Signal::derive(move || {
        vec![
            SelectionOption { display_name: String::from("HTTP"), value: String::from("HTTP") },
            SelectionOption { display_name: String::from("Git"), value: String::from("Git") },
        ]
    });

    let tooltip_content: TooltipContent = Arc::new(|| {
        view! {
            <div class="has-text-left has-text-weight-normal">
                <p>"HTTP is currently the only supported source kind."</p>
                <p>"Additional source kinds will be supported in the future."</p>
            </div>
        }.into_any()
    });

    view! {
        <Tooltip text=tooltip_content>
            <UserSelect
                options
                initial_option="Select source kind"
                getter
                setter
                label="Source Kind"
                is_disabled=true
            />
        </Tooltip>
    }
}
