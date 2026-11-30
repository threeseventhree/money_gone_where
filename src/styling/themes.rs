pub struct ThemeStyles {
    pub background: &'static str,
    pub card: &'static str,
    pub button: &'static str,
    pub input: &'static str,
    pub text_primary: &'static str,
    pub text_secondary: &'static str,
    pub border: &'static str,
}

pub const LIGHT: ThemeStyles = ThemeStyles {
    background: "bg-white",
    card: "bg-white",
    button: "bg-white text-black border-gray-200",
    input: "bg-white",
    text_primary: "text-gray-900",
    text_secondary: "text-gray-500",
    border: "border-gray-200",
};

pub const DARK: ThemeStyles = ThemeStyles {
    background: "bg-gray-950",
    card: "bg-gray-900",
    button: "bg-black text-white border-gray-400",
    input: "bg-gray-900",
    text_primary: "text-white",
    text_secondary: "text-gray-400",
    border: "border-gray-800",
};