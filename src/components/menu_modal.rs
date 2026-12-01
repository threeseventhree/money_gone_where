use dioxus::prelude::*;
use crate::{components::header::Header, settings::settings::Settings};

#[component]
pub fn MenuModal(display_menu_modal: Signal<bool>, pages: Vec<String>, current_page: Signal<String>) -> Element {
    let mut settings = use_context::<Signal<Settings>>();
    let styles = settings().theme();
    rsx! {
        div {
            class: "fixed inset-0 z-50",
            div {
                class: "w-full h-full flex flex-col {styles.background}",
                Header {display_menu_modal}
                for page in pages.iter() {
                    MenuButton {
                        name: page.clone(),
                        onclick: move |selected_page: String| {
                            current_page.set(selected_page);
                            display_menu_modal.set(false);
                        }
                    }
                }
            }
        }
    }
}
#[component]
fn MenuButton(name: String, onclick: EventHandler<String>) -> Element {
    let mut settings = use_context::<Signal<Settings>>();
    let styles = settings().theme();
    rsx! {
        button {
            class: "p-4 m-2 font-bold text-xl rounded-xl border {styles.background} {styles.text_primary} {styles.border}",
            onclick: move |_| onclick.call(name.clone()),
            "{name}"
        }
    }
}