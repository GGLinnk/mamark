use super::FontArgs;
use clap::Args;
use clap::builder::BoolishValueParser;
use mamark_core::{
    Density, FontSize, MarkOptions, Opacity, OptionsError, PreviewOptions, UncheckedMarkOptions,
    UncheckedPreviewOptions,
};

/// Settings of the visible layer.
#[derive(Args)]
pub struct VisibleArgs {
    /// Text printed on the image.
    #[arg(long, env = "MAMARK_LABEL", hide_env_values = true)]
    pub label: String,
    /// Opacity of the visible layer.
    #[arg(
        long,
        env = "MAMARK_OPACITY",
        hide_env_values = true,
        default_value_t = Opacity::default().value(),
        value_parser = str::parse::<f32>
    )]
    pub opacity: f32,
    /// Density of the stamp grid.
    #[arg(
        long,
        env = "MAMARK_DENSITY",
        hide_env_values = true,
        default_value_t = Density::default().value(),
        value_parser = str::parse::<u8>
    )]
    pub density: u8,
    /// Size of the stamped text, in source pixels.
    #[arg(
        long,
        env = "MAMARK_FONT_SIZE",
        hide_env_values = true,
        default_value_t = FontSize::default().value(),
        value_parser = str::parse::<u32>
    )]
    pub font_size: u32,
    /// Draw no crossing stamp and no diagonal.
    #[arg(
        long,
        env = "MAMARK_NO_CROSS",
        hide_env_values = true,
        value_parser = BoolishValueParser::new()
    )]
    pub no_cross: bool,
    #[command(flatten)]
    pub font: FontArgs,
}

impl VisibleArgs {
    /// The checked export settings and the font, which is read later.
    pub fn into_mark_options(
        self,
        key: String,
        invisible: bool,
    ) -> Result<(MarkOptions, FontArgs), OptionsError> {
        let options = MarkOptions::try_from(UncheckedMarkOptions {
            label: self.label,
            key,
            opacity: self.opacity,
            density: self.density,
            font_size: self.font_size,
            crossed: !self.no_cross,
            invisible,
            appearance: None,
        })?;
        Ok((options, self.font))
    }

    /// The checked preview settings and the font, which is read later.
    pub fn into_preview_options(
        self,
        max_edge: u32,
    ) -> Result<(PreviewOptions, FontArgs), OptionsError> {
        let options = PreviewOptions::try_from(UncheckedPreviewOptions {
            label: self.label,
            opacity: self.opacity,
            density: self.density,
            font_size: self.font_size,
            crossed: !self.no_cross,
            max_edge,
            appearance: None,
        })?;
        Ok((options, self.font))
    }
}
