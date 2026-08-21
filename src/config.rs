const DEFAULT_SIZE: u32 = 50;
const DEFAULT_FONT_HEIGHT: u32 = DEFAULT_SIZE / 5;
const DEFAULT_LINE_HEIGHT: u32 = DEFAULT_FONT_HEIGHT * 2;

pub struct CodeConfig {
    size: u32,
    label: Option<LabelConfig>,
}

impl CodeConfig {
    pub fn new() -> Self {
        CodeConfig {
            size: DEFAULT_SIZE,
            label: None,
        }
    }

    pub fn size(&self) -> u32 {
        self.size
    }

    pub fn set_size(&mut self, size: u32) -> &mut Self {
        self.size = size;
        self
    }

    pub fn label(&self) -> Option<&LabelConfig> {
        self.label.as_ref()
    }

    pub fn set_label(&mut self, label: LabelConfig) -> &mut Self {
        self.label = Some(label);
        self
    }
}

impl Default for CodeConfig {
    fn default() -> Self {
        Self::new()
    }
}

pub struct LabelConfig {
    text: String,
    font_size: u32,
    line_size: u32,
}

impl LabelConfig {
    pub fn new(text: &str) -> Self {
        LabelConfig {
            text: text.to_owned(),
            ..Default::default()
        }
    }

    pub fn new_with_size(text: &str, font_size: u32, line_size: u32) -> Self {
        LabelConfig {
            text: text.to_owned(),
            font_size,
            line_size,
        }
    }
}

impl Default for LabelConfig {
    fn default() -> Self {
        Self {
            text: Default::default(),
            font_size: DEFAULT_FONT_HEIGHT,
            line_size: DEFAULT_LINE_HEIGHT,
        }
    }
}
