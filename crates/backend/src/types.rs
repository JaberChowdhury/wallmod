#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BitDepthStyle {
    Bit32,
    Bit16,
    Bit8,
}

impl BitDepthStyle {
    pub const ALL: &[BitDepthStyle] = &[
        BitDepthStyle::Bit32,
        BitDepthStyle::Bit16,
        BitDepthStyle::Bit8,
    ];
    pub fn display_name(&self) -> &'static str {
        match self {
            BitDepthStyle::Bit32 => "32-bit (True Color)",
            BitDepthStyle::Bit16 => "16-bit (High Color)",
            BitDepthStyle::Bit8 => "8-bit (VGA Posterized)",
        }
    }
    pub fn to_code(&self) -> &'static str {
        match self {
            BitDepthStyle::Bit32 => "32",
            BitDepthStyle::Bit16 => "16",
            BitDepthStyle::Bit8 => "8",
        }
    }

    pub fn from_code(code: &str) -> Self {
        match code {
            "32" => BitDepthStyle::Bit32,
            "16" => BitDepthStyle::Bit16,
            "8" => BitDepthStyle::Bit8,
            _ => BitDepthStyle::Bit32,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RemapAlgorithm {
    Gaussian,
    Shepard,
    NearestNeighbor,
}

impl RemapAlgorithm {
    pub const ALL: &[RemapAlgorithm] = &[
        RemapAlgorithm::Gaussian,
        RemapAlgorithm::Shepard,
        RemapAlgorithm::NearestNeighbor,
    ];
}

impl std::fmt::Display for RemapAlgorithm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RemapAlgorithm::Gaussian => write!(f, "Gaussian (Smooth)"),
            RemapAlgorithm::Shepard => write!(f, "Shepard RBF (Sharp)"),
            RemapAlgorithm::NearestNeighbor => write!(f, "Nearest Neighbor (8-bit)"),
        }
    }
}
