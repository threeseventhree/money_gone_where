use dioxus::prelude::*;

use crate::{components::{footer::Footer, header::Header, recent_transactions_widget::RecentTransactionsWidget, transaction_calendar_widget::TransactionCalendarWidget}, settings::settings::Settings, transactions::transaction::Transaction};

#[component]
pub fn DashboardPage(display_menu_modal: Signal<bool>, transactions: Vec<Transaction>, display_transaction_modal: Signal<bool>) -> Element {
    let mut settings = use_context::<Signal<Settings>>();
    let styles = settings().theme();
    rsx! {
        div {
            class: "flex flex-col min-h-screen w-full {styles.background} {styles.border}",
            Header{
                display_menu_modal
            }
            div {
                class: "flex flex-col flex-1 {styles.background} {styles.border}",
                TransactionCalendarWidget {}
                RecentTransactionsWidget{
                    transactions
                }
            }
            Footer {
                display_transaction_modal
            }
        }
    }
}