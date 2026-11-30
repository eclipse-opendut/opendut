use leptos::prelude::*;
use opendut_lea_components::FontAwesomeIcon;

#[component]
pub(super) fn UserDetailCard(
    icon: FontAwesomeIcon,
    label: &'static str,
    #[prop(default=false)] center_content: bool,
    #[prop(default=false)] unboxed: bool,
    children: Children,
) -> impl IntoView {
    view! {
        <div
            class="is-flex-grow-1 mb-0"
            class=("box", !unboxed)
            class=("is-flex", center_content)
            class=("is-align-items-center", center_content)
        >
            <div class="columns is-mobile is-flex-grow-1 m-0">
                <div class="column is-narrow">
                    <div class="box is-shadowless icon is-large is-flex is-align-items-center has-background-primary-light p-3">
                        <i class=format!("{} fa-lg has-text-primary", icon.as_class()) />
                    </div>
                </div>
                <div class="column is-clipped">
                    <h3 class="has-text-grey mb-1">
                        { label }
                    </h3>
                    <div> { children() } </div>
                </div>
            </div>
        </div>
    }
}
