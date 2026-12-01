pub struct ThemeStyles {
    pub background: &'static str,
    pub card: &'static str,
    pub button: &'static str,
    pub button_active: &'static str,
    pub header_button: &'static str,
    pub input: &'static str,
    pub text_primary: &'static str,
    pub text_secondary: &'static str,
    pub text_negative: &'static str,
    pub icon: &'static str,
    pub border: &'static str,
}

pub const LIGHT: ThemeStyles = ThemeStyles {
    background: "bg-gray-50",
    card: "bg-white",
    button: "bg-white text-gray-700 hover:bg-gray-100",
    button_active: "bg-gray-900 text-white border-gray-900",
    header_button: "bg-white hover:bg-gray-100",
    input: "bg-white",
    text_primary: "text-gray-900",
    text_secondary: "text-gray-500",
    text_negative: "text-gray-900",
    icon: "text-gray-700",
    border: "border-gray-200",
};

pub const DARK: ThemeStyles = ThemeStyles {
    background: "bg-gray-950",
    card: "bg-gray-900",
    button: "bg-gray-900 text-gray-300 hover:bg-gray-800",
    button_active: "bg-white text-gray-900 border-white",
    header_button: "bg-gray-900 hover:bg-gray-800",
    input: "bg-gray-900",
    text_primary: "text-gray-100",
    text_secondary: "text-gray-300",
    text_negative: "text-gray-100",
    icon: "text-gray-300",
    border: "border-gray-800",
};