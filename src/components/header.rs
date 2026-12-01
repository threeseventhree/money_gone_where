use dioxus::prelude::*;
use dioxus_icons::lucide::{BadgeDollarSign, Menu};

use crate::settings::settings::Settings;

#[component]
pub fn Header(display_menu_modal: Signal<bool>) -> Element {
    let mut settings = use_context::<Signal<Settings>>();
    let styles = settings().theme();
    rsx! {
        div {
            class: "p-4 flex flex-row justify-between items-center border-b {styles.background} {styles.border}",
            div {
                class: "flex flex-row gap-2 items-center",
                div {
                    class: "{styles.icon}",
                    BadgeDollarSign {
                        size: 24
                    }
                }
                h1 {
                    class: "font-bold text-xl mb-1 {styles.text_primary}",
                    "Tracker"
                }
            }
            button {
                class: "p-2 rounded-3xl border transition-colors {styles.header_button} {styles.border} {styles.icon}",
                onclick: move |_| {
                    display_menu_modal.toggle();
                },
                Menu{}
            }
        }
    }
}