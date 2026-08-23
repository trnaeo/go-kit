use std::fmt;
use crate::ast::command::{GtpCommand, GtpCommandLine};

impl fmt::Display for GtpCommandLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(id) = self.id {
            write!(f, "{id} {}", self.command)
        } else {
            write!(f, "{}", self.command)
        }
    }
}

impl fmt::Display for GtpCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProtocolVersion => write!(f, "protocol_version"),
            Self::Name => write!(f, "name"),
            Self::Version => write!(f, "version"),
            Self::KnownCommand(cmd) => write!(f, "known_command {cmd}"),
            Self::ListCommands => write!(f, "list_commands"),
            Self::Quit => write!(f, "quit"),
            Self::BoardSize(size) => write!(f, "boardsize {size}"),
            Self::ClearBoard => write!(f, "clear_board"),
            Self::Komi(komi) => write!(f, "komi {komi}"),
            Self::FixedHandicap(n) => write!(f, "fixed_handicap {n}"),
            Self::PlaceFreeHandicap(n) => write!(f, "place_free_handicap {n}"),
            Self::SetFreeHandicap(pts) => {
                write!(f, "set_free_handicap")?;
                for p in pts {
                    write!(f, " {p}")?;
                }
                Ok(())
            }
            Self::Play(color, vertex) => write!(f, "play {color} {vertex}"),
            Self::GenMove(color) => write!(f, "genmove {color}"),
            Self::Undo => write!(f, "undo"),
            Self::TimeSettings {
                main_time,
                byo_yomi_time,
                byo_yomi_stones,
            } => write!(f, "time_settings {main_time} {byo_yomi_time} {byo_yomi_stones}"),
            Self::TimeLeft {
                color,
                time,
                stones,
            } => write!(f, "time_left {color} {time} {stones}"),
            Self::ShowBoard => write!(f, "showboard"),
            Self::FinalScore => write!(f, "final_score"),
            Self::FinalStatusList(status) => write!(f, "final_status_list {status}"),
            Self::LoadSgf(filename) => write!(f, "loadsgf {filename}"),
            Self::LzAnalyze {
                interval_centis,
                min_moves,
            } => {
                write!(f, "lz-analyze")?;
                if let Some(iv) = interval_centis {
                    write!(f, " {iv}")?;
                }
                if let Some(mm) = min_moves {
                    write!(f, " minmoves {mm}")?;
                }
                Ok(())
            }
            Self::KataAnalyze {
                color,
                interval_centis,
                ownership,
            } => {
                write!(f, "kata-analyze")?;
                if let Some(c) = color {
                    write!(f, " {c}")?;
                }
                if let Some(iv) = interval_centis {
                    write!(f, " {iv}")?;
                }
                if *ownership {
                    write!(f, " ownership true")?;
                }
                Ok(())
            }
            Self::LzGenMoveAnalyze {
                color,
                interval_centis,
            } => {
                write!(f, "lz-genmove_analyze {color}")?;
                if let Some(iv) = interval_centis {
                    write!(f, " {iv}")?;
                }
                Ok(())
            }
            Self::Custom { name, args } => {
                write!(f, "{name}")?;
                for arg in args {
                    write!(f, " {arg}")?;
                }
                Ok(())
            }
        }
    }
}
