use leptos::prelude::*;

#[component]
pub fn Divider(
    #[prop(default=false)] is_vertical: bool,
) -> impl IntoView {
    view! {
        <div
            class=format!("is-divider {}", if is_vertical { "is-vertical px-3" } else { "py-3" })
            role="separator"
        />
    }
}
