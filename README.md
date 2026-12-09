# MoneyGoneWhere

A lightweight personal expense tracker built with **Rust, Dioxus, and Tailwind CSS**.

MoneyGoneWhere helps you keep track of your daily expenses, organize transactions by category, and understand your spending habits through visual summaries.

Designed with a minimal interface, responsive layouts, and support for both light and dark themes.

## Features

- **Dashboard** — Overview of recent transactions and a calendar-based view of your spending activity.
- **Transaction Management** — Add and organize transactions with custom names, amounts, categories, and dates.
- **Transaction History** — Browse transactions by date and navigate between days.
- **Spending Analytics** — Visualize expenses using donut charts and category-based breakdowns.
- **Customizable Settings** — Configure your preferred currency, daily transaction threshold, and application theme.
- **Light & Dark Mode** — Switch between two carefully styled themes.
- **Local Storage** — Store transaction data locally using JSON.

## Screenshots

### Dashboard
<img src="screenshots/dashboard.jpg" width="350">

### Transaction List
<img src="screenshots/transactionList.jpg" width="350">

### Spending Summary
<img src="screenshots/summaries.jpg" width="350">

### Settings
<img src="screenshots/settings.jpg" width="350">

## Tech Stack

| Technology | Purpose |
|---|---|
| [Rust](https://www.rust-lang.org/) | Core application logic |
| [Dioxus](https://dioxuslabs.com/) | UI framework |
| [Tailwind CSS](https://tailwindcss.com/) | Styling |
| [Serde](https://serde.rs/) | Serialization and deserialization |
| [Serde JSON](https://docs.rs/serde_json/) | JSON data storage |
| [Lucide](https://lucide.dev/) | Icons |

## Getting Started

### Prerequisites

- Rust and Cargo
- Dioxus CLI 0.7.10 or compatible version

Install the Dioxus CLI:

```bash
cargo install dioxus-cli
```

### Clone the repository

```bash
git clone https://github.com/YOUR_USERNAME/MoneyGoneWhere.git
cd MoneyGoneWhere
```

### Run the application

For web:

```bash
dx serve --platform web
```

For desktop:

```bash
dx serve --platform desktop
```

## Building for Android

The application can also be compiled into an Android APK.

### Prerequisites

- Android SDK
- Android NDK
- Java JDK
- Android Rust compilation target

Install the ARM64 Rust target:

```bash
rustup target add aarch64-linux-android
```

Build the APK:

```bash
dx build --platform android --release --target aarch64-linux-android
```

The generated APK can be found under:

```text
target/dx/money_gone_where/release/android/app/
```

## Project Structure

```text
src/
├── components/
│   ├── header.rs
│   ├── menu_modal.rs
│   └── transaction_modal.rs
│
├── db/
│   ├── app_data.rs
│   └── storage.rs
│
├── pages/
│   ├── dashboard.rs
│   ├── transactionlist.rs
│   ├── summaries.rs
│   └── settings.rs
│
├── settings/
│   └── settings.rs
│
├── styling/
│   └── themes.rs
│
├── transactions/
│   ├── analytics.rs
│   ├── transaction.rs
│   ├── transaction_categories.rs
│   └── transaction_manager.rs
│
└── main.rs
```

## Data Storage

Application data is stored locally in JSON format.

- `transactions.json` — Transaction records.
- `settings.json` — Application preferences.

No external database or account is required.