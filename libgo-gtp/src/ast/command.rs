use crate::ast::color::Color;
use crate::ast::vertex::Vertex;

/// A full GTP command line consisting of an optional numeric sequence ID and the command itself.
#[derive(Debug, Clone, PartialEq)]
pub struct GtpCommandLine {
    pub id: Option<u32>,
    pub command: GtpCommand,
}

impl GtpCommandLine {
    /// Creates a new command line without an ID.
    pub const fn new(command: GtpCommand) -> Self {
        Self { id: None, command }
    }

    /// Creates a new command line with the specified sequence ID.
    pub const fn with_id(id: u32, command: GtpCommand) -> Self {
        Self { id: Some(id), command }
    }
}

/// Standard GTP version 2 commands and modern engine extensions (KataGo, Leela Zero).
#[derive(Debug, Clone, PartialEq)]
pub enum GtpCommand {
    // Standard GTP v2 Administrative Commands
    ProtocolVersion,
    Name,
    Version,
    KnownCommand(String),
    ListCommands,
    Quit,

    // Setup & Configuration
    BoardSize(u8),
    ClearBoard,
    Komi(f32),
    FixedHandicap(u32),
    PlaceFreeHandicap(u32),
    SetFreeHandicap(Vec<Vertex>),

    // Gameplay & Move Generation
    Play(Color, Vertex),
    GenMove(Color),
    Undo,

    // Time Management
    TimeSettings {
        main_time: u32,
        byo_yomi_time: u32,
        byo_yomi_stones: u32,
    },
    TimeLeft {
        color: Color,
        time: u32,
        stones: u32,
    },

    // Status & Inspection
    ShowBoard,
    FinalScore,
    FinalStatusList(String),
    LoadSgf(String),

    // Modern AI Extensions (KataGo / Leela Zero)
    LzAnalyze {
        interval_centis: Option<u32>,
        min_moves: Option<u32>,
    },
    KataAnalyze {
        color: Option<Color>,
        interval_centis: Option<u32>,
        ownership: bool,
    },
    LzGenMoveAnalyze {
        color: Color,
        interval_centis: Option<u32>,
    },

    // Raw/Generic command fallback
    Custom {
        name: String,
        args: Vec<String>,
    },
}

impl GtpCommand {
    /// Returns the canonical GTP name of the command.
    pub fn command_name(&self) -> &str {
        match self {
            Self::ProtocolVersion => "protocol_version",
            Self::Name => "name",
            Self::Version => "version",
            Self::KnownCommand(_) => "known_command",
            Self::ListCommands => "list_commands",
            Self::Quit => "quit",
            Self::BoardSize(_) => "boardsize",
            Self::ClearBoard => "clear_board",
            Self::Komi(_) => "komi",
            Self::FixedHandicap(_) => "fixed_handicap",
            Self::PlaceFreeHandicap(_) => "place_free_handicap",
            Self::SetFreeHandicap(_) => "set_free_handicap",
            Self::Play(..) => "play",
            Self::GenMove(_) => "genmove",
            Self::Undo => "undo",
            Self::TimeSettings { .. } => "time_settings",
            Self::TimeLeft { .. } => "time_left",
            Self::ShowBoard => "showboard",
            Self::FinalScore => "final_score",
            Self::FinalStatusList(_) => "final_status_list",
            Self::LoadSgf(_) => "loadsgf",
            Self::LzAnalyze { .. } => "lz-analyze",
            Self::KataAnalyze { .. } => "kata-analyze",
            Self::LzGenMoveAnalyze { .. } => "lz-genmove_analyze",
            Self::Custom { name, .. } => name.as_str(),
        }
    }

    /// Converts this command into a `GtpCommandLine` with an optional ID.
    pub fn with_id(self, id: u32) -> GtpCommandLine {
        GtpCommandLine {
            id: Some(id),
            command: self,
        }
    }

    /// Converts this command into a `GtpCommandLine` without an ID.
    pub fn without_id(self) -> GtpCommandLine {
        GtpCommandLine {
            id: None,
            command: self,
        }
    }
}
