use std::fmt;
use crate::ast::response::GtpResponse;

impl fmt::Display for GtpResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Success { id, text } => {
                match id {
                    Some(id) => {
                        if text.is_empty() {
                            write!(f, "={id}\n\n")
                        } else {
                            write!(f, "={id} {text}\n\n")
                        }
                    }
                    None => {
                        if text.is_empty() {
                            write!(f, "=\n\n")
                        } else {
                            write!(f, "= {text}\n\n")
                        }
                    }
                }
            }
            Self::Error { id, message } => {
                match id {
                    Some(id) => {
                        if message.is_empty() {
                            write!(f, "?{id}\n\n")
                        } else {
                            write!(f, "?{id} {message}\n\n")
                        }
                    }
                    None => {
                        if message.is_empty() {
                            write!(f, "?\n\n")
                        } else {
                            write!(f, "? {message}\n\n")
                        }
                    }
                }
            }
            Self::Analyze(info) => {
                for (i, m) in info.moves.iter().enumerate() {
                    if i > 0 {
                        write!(f, " ")?;
                    }
                    write!(
                        f,
                        "info move {} visits {} winrate {}",
                        m.move_vertex,
                        m.visits,
                        (m.winrate * 10000.0).round() as u32
                    )?;
                    if let Some(lead) = m.score_lead {
                        write!(f, " scoreLead {lead:.1}")?;
                    }
                    if let Some(order) = m.order {
                        write!(f, " order {order}")?;
                    }
                    if !m.pv.is_empty() {
                        write!(f, " pv")?;
                        for p in &m.pv {
                            write!(f, " {p}")?;
                        }
                    }
                }
                writeln!(f)
            }
            Self::Empty => Ok(()),
        }
    }
}
