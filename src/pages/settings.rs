use dioxus::prelude::*;
use dioxus_icons::lucide::{Settings};

use crate::components::header::Header;
use crate::settings::settings::Settings;

#[component]
pub fn SettingsPage(display_menu_modal: Signal<bool>) -> Element {
    let mut settings = use_context::<Signal<Settings>>();
    let styles = settings().theme();
    rsx! {
        div {
            class: "flex flex-col min-h-screen {styles.background}",
            Header {
                display_menu_modal
            }
            div {
                class: "m-2 p-4 rounded-xl border flex flex-col gap-4 {styles.card} {styles.border}",
                div {
                    class: "flex flex-row gap-2 items-center",
                    Settings{
                        size: 20,
                        class: "{styles.icon}"
                    }
                    h1 {
                        class: "font-bold text-xl mb-0.5 {styles.text_primary}",
                        "Settings"
                    }
                }
                
                div {
                    class: "flex flex-col gap-1",
                    h2 {
                        class: "font-bold text-lg {styles.text_primary}",
                        if settings().is_dark {
                            "Theme: Dark"
                        } else { "Theme: Light" }
                        
                    }
                    div {
                        class: "flex flex-row justify-between gap-1",
                        button {
                            class: "w-1/2 rounded-xl p-3 border font-bold {styles.button}",
                            onclick: move |_| {
                                settings.write().is_dark = false;
                            },
                            "Light"
                        }
                        button {
                            class: "w-1/2 rounded-xl p-3 border font-bold {styles.button}",
                            onclick: move |_| {
                                settings.write().is_dark = true;
                            },
                            "Dark"
                        }
                    }
                }
                div {
                    class: "flex flex-col gap-1",
                    h2 {
                        class: "font-bold text-lg {styles.text_primary}",
                        "Daily Transaction Threshold"
                    }
                    input {
                        class: "p-3 border rounded-xl outline-none focus:border-gray-500 transition-colors {styles.input} {styles.text_primary} {styles.border}",
                        min: "0",
                        r#type: "number",
                        placeholder: "ex. 1000",
                        value: "{settings().threshold}",
                        oninput: move |event| {
                            if let Ok(value) = event.value().parse::<i32>() {
                                settings.write().threshold = value;
                            }
                        }
                    }
                }
                div {
                    class: "flex flex-col gap-1",
                    h2 {
                        class: "font-bold text-lg {styles.text_primary}",
                        "Currency"
                    }
                    select {
                        class: "p-3 border rounded-xl outline-none transition-colors {styles.input} {styles.text_primary} {styles.border}",
                        onchange: move |event| {
                            settings.write().currency = event.value();
                        },
                        value: "{settings().currency}",
                        option{value: "MDL", "MDL"},
                        option{value: "USD", "USD"},
                        option{value: "EUR", "EUR"},
                    }
                }
            }
        }
    }
}