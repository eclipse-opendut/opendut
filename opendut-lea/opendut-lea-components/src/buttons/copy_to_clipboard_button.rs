use leptos::prelude::*;
use crate::{use_toaster, ButtonColor, ButtonSize, ButtonState, FontAwesomeIcon, IconButton, Toast};

#[component]
pub fn CopyToClipboardButton(
    #[prop(into)] text: String,
    #[prop(into)] name: String,
    #[prop(default=false)] auto_copy: bool,
) -> impl IntoView {
    let toaster = use_toaster();

    let success_message = format!("Successfully copied {name}.");
    let error_message = format!("Error while copying {name}.");

    let copy_action = Callback::new(move |clipboard_text: String| {
        let text = clipboard_text.clone();
        let toaster = toaster.clone();
        let success_message = success_message.clone();
        let error_message = error_message.clone();

        leptos::task::spawn_local(async move {
            let clipboard = window().navigator().clipboard();
            let clipboard_promise = clipboard.write_text(&text);

            match wasm_bindgen_futures::JsFuture::from(clipboard_promise).await {
                Ok(_) => {
                    toaster.toast(
                        Toast::builder()
                            .simple(success_message)
                            .success(),
                    );
                }
                Err(_) => {
                    toaster.toast(
                        Toast::builder()
                            .simple(error_message)
                            .error(),
                    );
                }
            };
        });
    });

    let auto_copy = RwSignal::new(auto_copy);

    Effect::new({
        let text = Clone::clone(&text);
        move || {
            if auto_copy.get() {
                auto_copy.set(false);
                copy_action.run(text.clone());
            }
        }
    });

    view! {
        <IconButton
            icon=FontAwesomeIcon::Copy
            color=ButtonColor::Light
            size=ButtonSize::Normal
            state=ButtonState::Enabled
            label="Copy to clipboard"
            on_action=move || {
                copy_action.run(text.clone());
            }
        />
    }
}

