
use dioxus::prelude::*;

use crate::{settings::settings::Settings, transactions::analytics::{
    CategorySpending,
    category_color,
}};

#[component]
pub fn CategoryLegend(spending: Vec<CategorySpending>, total: i32) -> Element {
    let mut settings = use_context::<Signal<Settings>>();
    let styles = settings().theme();
    rsx! {
        div {
            class: "flex flex-col gap-3 w-full",
            for item in spending.iter() {
                {
                    let percentage = if total > 0 {
                        item.amount as f64 / total as f64 * 100.0
                    } else {
                        0.0
                    };

                    let color = category_color(item.category);
                    rsx! {
                        div {
                            class: "flex items-center justify-between",
                            div {
                                class: "flex items-center gap-3",
                                div {
                                    class: "w-3 h-3 rounded-full",
                                    style: "background-color: {color};"
                                }
                                span {
                                    class: "font-medium text-sm {styles.text_primary}",
                                    "{item.category}"
                                }
                            }

                            div {
                                class: "flex items-center gap-3",
                                span {
                                    class: "font-semibold text-sm {styles.text_primary}",
                                    "{item.amount} {settings().currency}"
                                }
                                span {
                                    class: "text-xs w-12 text-right {styles.text_secondary}",
                                    "{percentage:.1}%"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
