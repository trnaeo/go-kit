use go_board_widget::{BoardTheme, StoneRenderStyle};
use serde::{Deserialize, Serialize};

/// Global configuration for the Go application.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppConfig {
    /// Active / default game rules.
    pub rules: RuleConfig,
    /// Appearance and visual preferences.
    pub appearance: AppearanceConfig,
    /// List of configured external Go AI engines.
    pub engines: Vec<EngineProfile>,
    /// Index of currently selected active engine, if any.
    pub active_engine_index: Option<usize>,
    /// Who plays Black and White in new games (human or bot).
    #[serde(default)]
    pub players: PlayersConfig,
    /// General system / environment settings.
    pub system: SystemConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            rules: RuleConfig::default(),
            appearance: AppearanceConfig::default(),
            engines: vec![
                EngineProfile {
                    name: "KataGo (Default)".to_string(),
                    executable: "katago".to_string(),
                    args: "gtp".to_string(),
                    working_dir: None,
                    timeout_ms: 15000,
                },
                EngineProfile {
                    name: "GNU Go".to_string(),
                    executable: "gnugo".to_string(),
                    args: "--mode gtp".to_string(),
                    working_dir: None,
                    timeout_ms: 5000,
                },
            ],
            active_engine_index: Some(0),
            players: PlayersConfig::default(),
            system: SystemConfig::default(),
        }
    }
}

/// Player assignment for new games: `None` is a human player, `Some(idx)` is the bot
/// at index `idx` in `AppConfig::engines`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PlayersConfig {
    pub black_engine_index: Option<usize>,
    pub white_engine_index: Option<usize>,
}

impl PlayersConfig {
    /// Keeps the assignment pointing at the same engines after the profile at `removed_idx`
    /// was deleted; a player using the deleted engine becomes human.
    pub fn engine_removed(&mut self, removed_idx: usize) {
        for slot in [&mut self.black_engine_index, &mut self.white_engine_index] {
            *slot = match *slot {
                Some(idx) if idx == removed_idx => None,
                Some(idx) if idx > removed_idx => Some(idx - 1),
                other => other,
            };
        }
    }
}

/// Game rules preferences for new games.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RuleConfig {
    /// Board dimension (9, 13, 19).
    pub board_size: u8,
    /// Default komi points.
    pub komi: f32,
    /// Handicap stone count (0 to 9).
    pub handicap: u32,
    /// Ruleset name (e.g. "japanese", "chinese").
    pub ruleset: String,
    /// Default time control settings.
    #[serde(default)]
    pub time_control: TimeControlConfig,
}

impl Default for RuleConfig {
    fn default() -> Self {
        Self {
            board_size: 19,
            komi: 6.5,
            handicap: 0,
            ruleset: "japanese".to_string(),
            time_control: TimeControlConfig::default(),
        }
    }
}

/// Time control configuration preferences.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimeControlConfig {
    /// Time control mode ("none", "sudden_death", "fischer", "japanese", "canadian")
    pub mode: String,
    pub main_time_minutes: u32,
    pub fischer_increment_seconds: u32,
    pub byoyomi_periods: u32,
    pub byoyomi_period_seconds: u32,
    pub canadian_stones: u32,
    pub canadian_period_seconds: u32,
}

impl Default for TimeControlConfig {
    fn default() -> Self {
        Self {
            mode: "japanese".to_string(),
            main_time_minutes: 20,
            fischer_increment_seconds: 10,
            byoyomi_periods: 3,
            byoyomi_period_seconds: 30,
            canadian_stones: 25,
            canadian_period_seconds: 600,
        }
    }
}

impl TimeControlConfig {
    pub fn to_time_control(&self) -> libgo_core::TimeControl {
        let main_time = self.main_time_minutes * 60;
        match self.mode.as_str() {
            "sudden_death" => libgo_core::TimeControl::SuddenDeath { main_time },
            "fischer" => libgo_core::TimeControl::Fischer {
                main_time,
                increment: self.fischer_increment_seconds,
            },
            "japanese" => libgo_core::TimeControl::Japanese {
                main_time,
                periods: self.byoyomi_periods,
                period_time: self.byoyomi_period_seconds,
            },
            "canadian" => libgo_core::TimeControl::Canadian {
                main_time,
                stones: self.canadian_stones,
                period_time: self.canadian_period_seconds,
            },
            _ => libgo_core::TimeControl::None,
        }
    }
}

/// Visual theme and rendering preferences.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppearanceConfig {
    /// Visual board theme choice.
    pub theme: ThemeChoice,
    /// Stone rendering style.
    pub stone_style: StoneStyleChoice,
    /// Heatmap overlay opacity (0.1 to 1.0).
    pub heatmap_opacity: f32,
    /// Whether to display coordinate labels (A-T, 1-19).
    pub show_coordinates: bool,
    /// Whether to display the live Score Estimation in Play mode.
    #[serde(default = "default_true")]
    pub show_score_estimation: bool,
    /// Whether to display the vertical Winrate Gauge in Play mode.
    #[serde(default = "default_true")]
    pub show_winrate_gauge: bool,
}

fn default_true() -> bool {
    true
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            theme: ThemeChoice::Kaya,
            stone_style: StoneStyleChoice::Realistic3D,
            heatmap_opacity: 0.75,
            show_coordinates: true,
            show_score_estimation: true,
            show_winrate_gauge: true,
        }
    }
}

/// Available board theme options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeChoice {
    #[default]
    Kaya,
    ShinKaya,
    DarkSlate,
    FlatLight,
}

impl ThemeChoice {
    pub fn all() -> &'static [ThemeChoice] {
        &[
            ThemeChoice::Kaya,
            ThemeChoice::ShinKaya,
            ThemeChoice::DarkSlate,
            ThemeChoice::FlatLight,
        ]
    }

    pub fn to_board_theme(self) -> BoardTheme {
        match self {
            Self::Kaya => BoardTheme::kaya(),
            Self::ShinKaya => BoardTheme::shin_kaya(),
            Self::DarkSlate => BoardTheme::dark_slate(),
            Self::FlatLight => BoardTheme::flat_light(),
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Kaya => "Classic Kaya Wood",
            Self::ShinKaya => "Light Shin-Kaya",
            Self::DarkSlate => "Dark Slate",
            Self::FlatLight => "Minimalist Flat Light",
        }
    }
}

/// Available stone rendering styles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum StoneStyleChoice {
    #[default]
    Realistic3D,
    FlatModern,
}

impl StoneStyleChoice {
    pub fn all() -> &'static [StoneStyleChoice] {
        &[StoneStyleChoice::Realistic3D, StoneStyleChoice::FlatModern]
    }

    pub fn to_render_style(self) -> StoneRenderStyle {
        match self {
            Self::Realistic3D => StoneRenderStyle::Realistic3D,
            Self::FlatModern => StoneRenderStyle::FlatModern,
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Realistic3D => "3D Shaded (Realistic)",
            Self::FlatModern => "Flat Modern",
        }
    }
}

fn default_engine_timeout() -> u64 {
    15000
}

/// Profile for an external Go AI engine (KataGo, GNU Go, Leela Zero).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineProfile {
    /// Human-readable label displayed in UI (e.g. "KataGo 40-block").
    pub name: String,
    /// Path to the executable binary.
    pub executable: String,
    /// Command line arguments (e.g. `gtp -model network.bin.gz -config default.cfg`).
    pub args: String,
    /// Optional working directory.
    pub working_dir: Option<String>,
    /// Startup and test response timeout in milliseconds (default 15000ms / 15s).
    #[serde(default = "default_engine_timeout")]
    pub timeout_ms: u64,
}

impl EngineProfile {
    pub fn new(
        name: impl Into<String>,
        executable: impl Into<String>,
        args: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            executable: executable.into(),
            args: args.into(),
            working_dir: None,
            timeout_ms: 15000,
        }
    }
}

/// System and file environment preferences.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemConfig {
    /// Default player black name.
    pub default_player_black: String,
    /// Default player white name.
    pub default_player_white: String,
    /// Auto-save interval in seconds (0 = disabled).
    pub auto_save_seconds: u32,
    /// Delay between automated engine moves in milliseconds (default 500ms).
    pub bot_move_delay_ms: u64,
    /// Whether to record AI/Evaluation analysis to SGF during Play mode.
    #[serde(default = "default_true")]
    pub record_analysis_in_play: bool,
    /// Whether to fallback to recording internal score estimation when no AI engine is active.
    #[serde(default = "default_true")]
    pub record_internal_score_if_no_ai: bool,
    /// Whether to enable verbose GTP communication debug logging to stderr.
    #[serde(default)]
    pub debug_gtp_logging: bool,
}

impl Default for SystemConfig {
    fn default() -> Self {
        Self {
            default_player_black: "Black".to_string(),
            default_player_white: "White".to_string(),
            auto_save_seconds: 0,
            bot_move_delay_ms: 500,
            record_analysis_in_play: true,
            record_internal_score_if_no_ai: true,
            debug_gtp_logging: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_config_serde() {
        let config = AppConfig::default();
        let json = serde_json::to_string(&config).expect("Serialize to json");
        let deserialized: AppConfig = serde_json::from_str(&json).expect("Deserialize from json");
        assert_eq!(config, deserialized);
        assert_eq!(config.engines.len(), 2);
    }

    #[test]
    fn test_config_without_players_section_still_loads() {
        let mut json = serde_json::to_value(AppConfig::default()).expect("Serialize to json");
        json.as_object_mut()
            .expect("Config is an object")
            .remove("players");

        let config: AppConfig = serde_json::from_value(json).expect("Older config loads");
        assert_eq!(config.players, PlayersConfig::default());
    }

    #[test]
    fn test_players_follow_engine_removal() {
        let mut players = PlayersConfig {
            black_engine_index: Some(1),
            white_engine_index: Some(2),
        };
        players.engine_removed(1);
        assert_eq!(players.black_engine_index, None);
        assert_eq!(players.white_engine_index, Some(1));

        players.engine_removed(3);
        assert_eq!(players.white_engine_index, Some(1));
    }
}
