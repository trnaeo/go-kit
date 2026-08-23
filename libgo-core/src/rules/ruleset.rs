use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScoringMethod {
    Territory, // Japanese: Surrounded territory + prisoners + komi
    Area,      // Chinese / Tromp-Taylor: Stones on board + surrounded territory + komi
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KoRule {
    Simple,
    PositionalSuperko,
    SituationalSuperko,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RuleSet {
    #[default]
    Japanese,
    Chinese,
    AGA,
    TrompTaylor,
}

impl RuleSet {
    #[inline]
    pub fn scoring_method(self) -> ScoringMethod {
        match self {
            Self::Japanese => ScoringMethod::Territory,
            Self::Chinese | Self::AGA | Self::TrompTaylor => ScoringMethod::Area,
        }
    }

    #[inline]
    pub fn default_komi(self) -> f32 {
        match self {
            Self::Japanese => 6.5,
            Self::Chinese | Self::AGA | Self::TrompTaylor => 7.5,
        }
    }

    #[inline]
    pub fn allows_suicide(self) -> bool {
        match self {
            Self::TrompTaylor => true,
            Self::Japanese | Self::Chinese | Self::AGA => false,
        }
    }

    #[inline]
    pub fn ko_rule(self) -> KoRule {
        match self {
            Self::Japanese => KoRule::Simple,
            Self::Chinese | Self::TrompTaylor => KoRule::PositionalSuperko,
            Self::AGA => KoRule::SituationalSuperko,
        }
    }

    pub fn from_sgf_str(s: &str) -> Self {
        match s.to_lowercase().trim() {
            "japanese" | "jp" => Self::Japanese,
            "chinese" | "cn" | "zh" => Self::Chinese,
            "aga" => Self::AGA,
            "tromp-taylor" | "tromptaylor" => Self::TrompTaylor,
            _ => Self::Japanese,
        }
    }
}

impl fmt::Display for RuleSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Japanese => write!(f, "Japanese"),
            Self::Chinese => write!(f, "Chinese"),
            Self::AGA => write!(f, "AGA"),
            Self::TrompTaylor => write!(f, "Tromp-Taylor"),
        }
    }
}
