use leptos::prelude::*;
use opendut_lea_components::{CopyToClipboardButton, FontAwesomeIcon};

#[component]
pub fn AboutCard(
    icon: FontAwesomeIcon,
    #[prop(into)] label: String,
    #[prop(into)] text: String,
    #[prop(default=false)] copyable: bool,
) -> impl IntoView {
    let tooltip = text.clone();
    let copy_text = text.clone();
    let copy_name = label.clone();

    view! {
        <div class="box">
            <div class="columns is-mobile m-0">
                <div class="column is-narrow">
                    <div
                        class="box is-shadowless icon is-large is-flex is-align-items-center has-background-primary-light p-3"
                    >
                        <i class=format!("{} fa-lg has-text-primary", icon.as_class()) />
                    </div>
                </div>
                <div class="column is-clipped">
                    <p class="has-text-grey"> { label } </p>
                    <p class="is-clipped dut-text-ellipsis has-text-weight-medium" title=tooltip> { text } </p>
                </div>
                { copyable.then(|| view! {
                    <div class="column is-narrow is-align-self-center">
                        <CopyToClipboardButton text=copy_text name=copy_name />
                    </div>
                })}
            </div>
        </div>
    }
}
