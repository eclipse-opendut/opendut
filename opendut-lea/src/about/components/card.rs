use leptos::prelude::*;
use opendut_lea_components::FontAwesomeIcon;

#[component]
pub fn AboutCard(
    icon: FontAwesomeIcon,
    #[prop(into)] label: String,
    #[prop(into)] text: String,
) -> impl IntoView {
    let tooltip = text.clone();

    view! {
        <div class="box">
            <div class="columns is-mobile m-0">
                <div class="column is-narrow">
                    <div
                        class="box is-shadowless icon is-large is-flex is-align-items-center has-background-info-light p-3"
                    >
                        <i class=format!("{} fa-lg has-text-info", icon.as_class()) />
                    </div>
                </div>
                <div class="column is-clipped">
                    <p class="has-text-grey"> { label } </p>
                    <p class="is-size-5 is-clipped dut-text-ellipsis" title=tooltip> { text } </p>
                </div>
            </div>
        </div>
    }
}
