use std::cmp::Reverse;

use dioxus::prelude::*;
use chrono::{NaiveDate, Duration};
use dioxus_icons::lucide::{ArrowLeft, ArrowRight};

use crate::components::{header::Header, transaction_item::TransactionItem, footer::Footer};
use crate::settings::settings::Settings;
use crate::transactions::{transaction::Transaction};

#[component]
pub fn TransactionListPage(display_menu_modal: Signal<bool>, display_transaction_modal: Signal<bool>, transactions: Vec<Transaction>) -> Element {
    let mut settings = use_context::<Signal<Settings>>();
    let styles = settings().theme();
    rsx! {
        div {
            class: "flex flex-col min-h-screen {styles.background}",
            Header{
                display_menu_modal
            }
            TransactionList {
                transactions
            }
            Footer {
                display_transaction_modal
            }
        }
    }
}
#[component]
fn TransactionList(transactions: Vec<Transaction>) -> Element {
    let mut settings = use_context::<Signal<Settings>>();
    let styles = settings().theme();

    let selected_date = use_signal(|| chrono::Local::now().date_naive());
    let mut filtered_transactions: Vec<Transaction> = transactions
    .iter()
    .filter(|transaction| transaction.date == selected_date())
    .cloned()
    .collect();
    filtered_transactions.sort_by_key(|t| Reverse((t.date, t.time)));
    rsx! {
        div {
            class: "m-2 p-4 rounded-xl border flex flex-col flex-1 min-h-0 gap-4 {styles.border} {styles.background}",
            div {
                class: "flex flex-col gap-2 ",
                h1 {
                    class: "font-bold text-xl {styles.text_primary}",
                    "Transaction List"
                }
                DateNavigator {
                    selected_date
                }
            }
            if filtered_transactions.is_empty() {
                div {
                    class: "flex-1 flex items-center justify-center",

                    p {
                        class: "font-medium text-lg {styles.text_secondary}",
                        "No transactions yet"
                    }
                }
            } else {
                div {
                    class: "flex flex-col flex-1 min-h-0 gap-2 overflow-y-auto",

                    for transaction in filtered_transactions.iter() {
                        TransactionItem {
                            name: Some(transaction.name.clone()),
                            amount: Some(transaction.amount),
                            category: Some(transaction.category.to_string()),
                            date: Some(transaction.date.format("%d-%m-%y").to_string())
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn DateNavigator(mut selected_date: Signal<NaiveDate>) -> Element {
    let mut settings = use_context::<Signal<Settings>>();
    let styles = settings().theme();

    let date = selected_date().format("%d %B %Y");
    rsx! {
        div {
            class: "flex flex-row justify-between items-center",

            h2 {
                class: "text-md {styles.text_secondary}",
                "{date}"
            }

            div {
                class: "flex flex-row gap-2",

                button {
                    class: "p-2 rounded-3xl border {styles.border}",
                    onclick: move |_| {
                        selected_date.set(selected_date() - Duration::days(1));
                    },
                    div {
                        class: "{styles.icon}",
                        ArrowLeft { size: 20 }
                    }
                    
                }

                button {
                    class: "p-2 rounded-3xl border {styles.border}",
                    onclick: move |_| {
                        selected_date.set(selected_date() + Duration::days(1));
                    },
                    div {
                        class: "{styles.icon}",
                        ArrowRight { size: 20 }
                    }
                    
                }
            }
        }
    }
}