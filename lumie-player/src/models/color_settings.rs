use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColorSpace {
    #[default]
    Auto,
    Rec601Ntsc,
    Rec601Pal,
    Rec709,
    Srgb,
    DisplayP3,
    Rec2020,
    Pq,
    Hlg,
    DciP3,
    Custom,
}
impl ColorSpace {
    pub const ALL: [Self; 11] = [
        Self::Auto,
        Self::Rec601Ntsc,
        Self::Rec601Pal,
        Self::Rec709,
        Self::Srgb,
        Self::DisplayP3,
        Self::Rec2020,
        Self::Pq,
        Self::Hlg,
        Self::DciP3,
        Self::Custom,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Rec601Ntsc => "Rec.601 NTSC",
            Self::Rec601Pal => "Rec.601 PAL",
            Self::Rec709 => "Rec.709",
            Self::Srgb => "sRGB",
            Self::DisplayP3 => "Display P3",
            Self::Rec2020 => "Rec.2020 SDR",
            Self::Pq => "Rec.2100 PQ",
            Self::Hlg => "Rec.2100 HLG",
            Self::DciP3 => "DCI-P3",
            Self::Custom => "Custom",
        }
    }
    pub fn primaries(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Rec601Ntsc => "bt.601-525",
            Self::Rec601Pal => "bt.601-625",
            Self::Rec709 | Self::Srgb => "bt.709",
            Self::DisplayP3 => "display-p3",
            Self::Rec2020 | Self::Pq | Self::Hlg => "bt.2020",
            Self::DciP3 => "dci-p3",
            Self::Custom => "auto",
        }
    }
    pub fn transfer(self, _output: bool) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Srgb | Self::DisplayP3 => "srgb",
            Self::Pq => "pq",
            Self::Hlg => "hlg",
            Self::DciP3 => "gamma2.6",
            Self::Custom => "auto",
            _ => "bt.1886",
        }
    }
    pub fn matrix(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Rec601Ntsc | Self::Rec601Pal => "bt.601",
            Self::Rec2020 | Self::Pq | Self::Hlg => "bt.2020-ncl",
            Self::Custom => "auto",
            _ => "bt.709",
        }
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColorRange {
    #[default]
    Auto,
    Limited,
    Full,
}
impl ColorRange {
    pub const ALL: [Self; 3] = [Self::Auto, Self::Limited, Self::Full];
    pub fn value(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Limited => "limited",
            Self::Full => "full",
        }
    }
}
macro_rules! color_values {
    ($name:ident, $first:ident => $value:literal, $($variant:ident => $text:literal),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $name { #[default] $first, $($variant),+ }
        impl $name {
            pub const ALL: &'static [Self] = &[Self::$first, $(Self::$variant),+];
            pub fn value(self) -> &'static str { match self { Self::$first => $value, $(Self::$variant => $text),+ } }
        }
    };
}
color_values!(Primaries, Auto => "auto", Ntsc => "bt.601-525", Pal => "bt.601-625", Bt709 => "bt.709", Bt2020 => "bt.2020", DisplayP3 => "display-p3", DciP3 => "dci-p3");
color_values!(Transfer, Auto => "auto", Bt1886 => "bt.1886", Srgb => "srgb", Gamma22 => "gamma2.2", Gamma24 => "gamma2.4", Gamma26 => "gamma2.6", Pq => "pq", Hlg => "hlg");
color_values!(Matrix, Auto => "auto", Bt601 => "bt.601", Bt709 => "bt.709", Bt2020 => "bt.2020-ncl");
color_values!(ToneMapping, Auto => "auto", Clip => "clip", Reinhard => "reinhard", Hable => "hable", Mobius => "mobius", Bt2390 => "bt.2390");
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColorDescription {
    pub primaries: Primaries,
    pub transfer: Transfer,
    pub matrix: Matrix,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColorSettings {
    pub input: ColorSpace,
    pub output: ColorSpace,
    pub input_range: ColorRange,
    pub output_range: ColorRange,
    pub custom_input: ColorDescription,
    pub custom_output: ColorDescription,
    pub tone_mapping: ToneMapping,
    /// Zero delegates peak luminance to mpv.
    pub target_peak: u32,
    pub icc_profile: String,
}
impl ColorSettings {
    pub fn reset_input(&mut self) {
        self.input = Default::default();
        self.input_range = Default::default();
        self.custom_input = Default::default();
    }
    pub fn output_primaries(&self) -> &str {
        if self.output == ColorSpace::Custom {
            self.custom_output.primaries.value()
        } else {
            self.output.primaries()
        }
    }
    pub fn output_transfer(&self) -> &str {
        if self.output == ColorSpace::Custom {
            self.custom_output.transfer.value()
        } else {
            self.output.transfer(true)
        }
    }
    pub fn hdr_output(&self) -> bool {
        matches!(self.output_transfer(), "pq" | "hlg")
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.target_peak != 0 && !(10..=10000).contains(&self.target_peak) {
            return Err("Target peak must be Auto (0) or 10..10000 nits".into());
        }
        if self.output_transfer() == "hlg" {
            return Err(
                "D3D11 does not provide HLG output. Select PQ output for HDR display".into(),
            );
        }
        if self.hdr_output() && self.output_primaries() != "bt.2020" {
            return Err("PQ output requires BT.2020 primaries for the D3D11 HDR10 color space".into());
        }
        if !self.icc_profile.is_empty() {
            if self.hdr_output() {
                return Err("ICC and explicit HDR output cannot be combined".into());
            }
            use std::io::Read;
            let mut file = std::fs::File::open(&self.icc_profile)
                .map_err(|error| format!("Cannot read ICC profile: {error}"))?;
            let mut bytes = [0u8; 128];
            file.read_exact(&mut bytes)
                .map_err(|error| format!("Cannot read ICC header: {error}"))?;
            let size = u32::from_be_bytes(bytes[..4].try_into().unwrap()) as u64;
            if size < 128
                || size > file.metadata().map_err(|error| error.to_string())?.len()
                || &bytes[36..40] != b"acsp"
                || &bytes[16..20] != b"RGB "
                || &bytes[12..16] != b"mntr"
            {
                return Err("Select a valid RGB display ICC profile".into());
            }
        }
        Ok(())
    }
    pub fn filter(&self, rgb: bool) -> Option<String> {
        let (primaries, transfer, matrix) = if self.input == ColorSpace::Custom {
            (
                self.custom_input.primaries.value(),
                self.custom_input.transfer.value(),
                self.custom_input.matrix.value(),
            )
        } else {
            (
                self.input.primaries(),
                self.input.transfer(false),
                self.input.matrix(),
            )
        };
        let mut args = vec![];
        for (key, value) in [("primaries", primaries), ("gamma", transfer)] {
            if value != "auto" {
                args.push(format!("{key}={value}"));
            }
        }
        if !rgb && matrix != "auto" {
            args.push(format!("colormatrix={matrix}"));
        }
        if self.input_range != ColorRange::Auto {
            args.push(format!("colorlevels={}", self.input_range.value()));
        }
        if args.is_empty() {
            None
        } else {
            Some(format!("@lumie_color:format={}", args.join(":")))
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn auto_has_no_filter() {
        assert_eq!(ColorSettings::default().filter(false), None);
    }
    #[test]
    fn rgb_preserves_matrix() {
        let settings = ColorSettings {
            input: ColorSpace::Rec709,
            ..Default::default()
        };
        assert!(!settings.filter(true).unwrap().contains("colormatrix"));
        assert!(
            settings
                .filter(false)
                .unwrap()
                .contains("colormatrix=bt.709")
        );
    }
    #[test]
    fn custom_channels_and_hdr_validation() {
        let mut settings = ColorSettings {
            input: ColorSpace::Custom,
            custom_input: ColorDescription {
                primaries: Primaries::Bt2020,
                transfer: Transfer::Pq,
                matrix: Matrix::Bt2020,
            },
            ..Default::default()
        };
        assert_eq!(
            settings.filter(false).unwrap(),
            "@lumie_color:format=primaries=bt.2020:gamma=pq:colormatrix=bt.2020-ncl"
        );
        assert!(!settings.filter(true).unwrap().contains("colormatrix"));
        settings.output = ColorSpace::Custom;
        settings.custom_output.transfer = Transfer::Hlg;
        assert!(settings.validate().is_err());
        settings.custom_output.transfer = Transfer::Pq;
        settings.custom_output.primaries = Primaries::Bt2020;
        settings.icc_profile = "profile.icc".into();
        assert!(settings.validate().unwrap_err().contains("ICC"));
        settings.icc_profile.clear();
        settings.target_peak = 9;
        assert!(settings.validate().is_err());
        settings.target_peak = 100;
        assert!(settings.validate().is_ok());
        settings.reset_input();
        assert_eq!(settings.filter(false), None);
        assert_eq!(settings.custom_input, ColorDescription::default());
        assert!(settings.hdr_output());
    }

    #[test]
    fn legacy_settings_default() {
        let settings: crate::models::AppSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(settings.color_output, ColorSettings::default());
    }
}
