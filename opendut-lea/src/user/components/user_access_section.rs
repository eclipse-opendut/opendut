use leptos::prelude::*;
use opendut_lea_components::{FontAwesomeIcon, Tag};
use super::user_detail_card::UserDetailCard;

#[component]
pub(super) fn UserAccessSection(
    icon: FontAwesomeIcon,
    label: &'static str,
    empty_text: &'static str,
    items: Vec<String>,
) -> impl IntoView {
    view! {
        <UserDetailCard icon label unboxed=true>
            {if items.is_empty() {
                view! { <p class="has-text-grey is-italic"> { empty_text } </p> }.into_any()
            } else {
                view! {
                    <div class="tags dut-profile-tags">
                        {items.into_iter().map(|item| view! { <Tag text=item /> }).collect_view()}
                    </div>
                }.into_any()
            }}
        </UserDetailCard>
    }
}
