use dioxus::prelude::*;

use crate::settings::settings::Settings;

#[component]
pub fn TransactionItem(name: Option<String>, amount: Option<i32>, category: Option<String>, date: Option<String>) -> Element {
    let mut settings = use_context::<Signal<Settings>>();
    let styles = settings().theme();
    rsx! {
        div {
            class: "flex flex-row justify-between items-center p-4 rounded-xl border border-gray-200 min-h-[80px]",
            div {
                class: "flex flex-col gap-1",
                h1 {
                    class: "text-xl font-bold {styles.text_primary}",
                    if let Some(name) = name {
                        "{name}"
                    } else {
                        span {
                            class: "{styles.text_secondary}",
                            "No transaction"
                        }
                    }
                }
                if let (Some(date), Some(amount)) = (date, amount) {
                    div {
                        class: "flex flex-row gap-1",
                        p {
                            class: "text-sm {styles.text_secondary}",
                            "{date}"
                        }

                        p {
                            class: "text-sm {styles.text_secondary}",
                            "• {amount} {settings().currency}"
                        }
                    }
                }
            }
            if let Some(category) = category {
                div {
                    class: "p-2 border rounded-2xl {styles.border}",
                    h2 {
                        class: "text-sm font-bold {styles.text_secondary}",
                        "{category}"
                    }
                }
            }
        }
    }
}