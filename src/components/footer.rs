use dioxus::prelude::*;
use dioxus_icons::lucide::Plus;

use crate::settings::settings::Settings;

#[component]
pub fn Footer(display_transaction_modal: Signal<bool>) -> Element {
    let mut settings = use_context::<Signal<Settings>>();
    let styles = settings().theme();
    rsx! {
        div {
            class: "p-4 flex flex-row justify-between items-center {styles.background} {styles.border}",
            h1 {
                class: "text-xl font-bold mb-1 {styles.text_primary}",
                "373's transactions"
            }
            button {
                class: "p-2 rounded-3xl border border-gray-200 {styles.button}",
                onclick: move |_| {
                    display_transaction_modal.set(true);
                },
                div {
                    class: "{styles.icon}",
                    Plus{}
                }
            }
        }
    }
}