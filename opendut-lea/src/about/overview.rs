use leptos::prelude::*;
use crate::components::BasePageContainer;

use shadow_rs::shadow;
use opendut_lea_components::{ButtonColor, ButtonSize, ButtonState, FontAwesomeIcon, IconButton};
use crate::about::AboutCard;
use crate::util::format_datetime;

shadow!(build);

#[component]
pub fn AboutOverview() -> impl IntoView {
    view! {
        <BasePageContainer
            title="About"
            breadcrumbs=Vec::new()
            controls=view! {
                <a href="https://opendut.eclipse.dev/" rel="external" target="_blank">
                    <IconButton
                        icon=FontAwesomeIcon::ExternalLink
                        color=ButtonColor::Link
                        size=ButtonSize::Normal
                        state=ButtonState::Enabled
                        label="openDuT Project Overview"
                        show_label=true
                        skip_stop_propagation=true
                        on_action=||{}
                    />
                </a>
            }
        >
            <div class="columns is-multiline mt-4">
                <div class="column is-half">
                    <AboutCard
                        icon=FontAwesomeIcon::Tag
                        label="Version"
                        text=build::PKG_VERSION
                    />
                </div>
                <div class="column is-half">
                    <AboutCard
                        icon=FontAwesomeIcon::Code
                        label="Revision"
                        text=build::COMMIT_HASH
                        copyable=true
                    />
                </div>
                <div class="column is-half">
                    <AboutCard
                        icon=FontAwesomeIcon::Calendar
                        label="Revision Date"
                        text=format_datetime(build::COMMIT_DATE).unwrap_or_else(|_| build::COMMIT_DATE.to_owned())
                    />
                </div>
                <div class="column is-half">
                    <AboutCard
                        icon=FontAwesomeIcon::Layer
                        label="Build Date"
                        text=format_datetime(build::BUILD_TIME).unwrap_or_else(|_| build::BUILD_TIME.to_owned())
                    />
                </div>
            </div>
        </BasePageContainer>
    }
}
