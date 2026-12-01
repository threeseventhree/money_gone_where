
use dioxus::prelude::*;
use chrono::{Datelike, Local};

use crate::{
    components::{
        category_legend::CategoryLegend, donut_chart::DonutChart, footer::Footer, header::Header, month_selector::MonthSelector,
    }, settings::settings::Settings, transactions::{
        analytics::{
            calculate_monthly_spending,
            calculate_total,
        }, transaction::Transaction,
    },
};

#[component]
pub fn SummariesPage(display_menu_modal: Signal<bool>, display_transaction_modal: Signal<bool>, transactions: Vec<Transaction>) -> Element {
    let mut settings = use_context::<Signal<Settings>>();
    let styles = settings().theme();

    let now = Local::now();
    let selected_month = use_signal(|| {(now.month(), now.year())});
    let (month, year) = selected_month();
    let spending = calculate_monthly_spending(
        &transactions,
        month,
        year,
    );
    let total = calculate_total(&spending);
    rsx! {
        div {
            class: "flex flex-col min-h-screen {styles.background}",
            Header {
                display_menu_modal
            }
            main {
                class: "flex flex-col flex-1 p-4 gap-4",
                div {
                    class: "flex items-center justify-between",
                    h1 {
                        class: "font-bold text-2xl mb-2 {styles.text_primary}",
                        "Summary"
                    }
                    MonthSelector {
                        selected_month
                    }
                }
                div {
                    class: "flex flex-col gap-4 p-4 rounded-xl border {styles.border}",
                    DonutChart {
                        spending: spending.clone(),
                        total,
                    }
                    div {
                        class: "border-t pt-4 {styles.border}",
                        h2 {
                            class: "font-bold text-lg mb-4 {styles.text_secondary}",
                            "Categories"
                        }
                        CategoryLegend {
                            spending: spending.clone(),
                            total,
                        }
                    }
                }
                div {
                    class: "flex flex-col gap-1 p-4 rounded-xl border {styles.border}",
                    span {
                        class: "text-sm {styles.text_secondary}",
                        "Total spending"
                    }
                    h2 {
                        class: "font-bold text-2xl {styles.text_primary}",
                        "{total} {settings().currency}"
                    }
                }
            }
            Footer {
                display_transaction_modal
            }
        }
    }
}
