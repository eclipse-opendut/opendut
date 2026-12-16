use leptos::prelude::*;
use opendut_lea_components::WarningMessage;

#[component]
pub fn ViperExperimentalNotice() -> impl IntoView {
    view! {
        <WarningMessage
            text="VIPER is experimental and still under development. Features may change in future releases."
        />
    }
}
