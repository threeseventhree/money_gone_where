#[derive(Clone, PartialEq)]
pub struct Settings {
    pub is_dark: bool,
    pub currency: String,
    pub threshold: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            is_dark: false,
            currency: "MDL".to_string(),
            threshold: 500,
        }
    }
}