use std::fmt;

/// Defines the time management rules for a match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TimeControl {
    #[default]
    None,
    /// Absolute time without overtime.
    SuddenDeath {
        main_time: u32, // Seconds
    },
    /// Main time with increment added per played move.
    Fischer {
        main_time: u32, // Seconds
        increment: u32, // Seconds added per move
    },
    /// Japanese byo-yomi: after main time expires, a number of periods of fixed duration.
    Japanese {
        main_time: u32,   // Seconds
        periods: u32,     // Number of byo-yomi periods
        period_time: u32, // Duration of each period in seconds
    },
    /// Canadian overtime: after main time expires, must play a quota of stones in a given time.
    Canadian {
        main_time: u32,   // Seconds
        stones: u32,      // Number of stones required
        period_time: u32, // Total time for quota in seconds
    },
}

impl TimeControl {
    /// Formats the time control as a human-readable label.
    pub fn label(&self) -> String {
        match self {
            Self::None => "No Time Limit".to_string(),
            Self::SuddenDeath { main_time } => {
                format!("Sudden Death ({})", format_seconds_mins(*main_time))
            }
            Self::Fischer {
                main_time,
                increment,
            } => {
                format!(
                    "Fischer ({} + {}s/move)",
                    format_seconds_mins(*main_time),
                    increment
                )
            }
            Self::Japanese {
                main_time,
                periods,
                period_time,
            } => {
                format!(
                    "Japanese ({} + {}x{}s)",
                    format_seconds_mins(*main_time),
                    periods,
                    period_time
                )
            }
            Self::Canadian {
                main_time,
                stones,
                period_time,
            } => {
                format!(
                    "Canadian ({} + {} st / {})",
                    format_seconds_mins(*main_time),
                    stones,
                    format_seconds_mins(*period_time)
                )
            }
        }
    }

    /// Generates the SGF `TM` (Time Main) value in seconds.
    pub fn to_sgf_tm(&self) -> Option<String> {
        match self {
            Self::None => None,
            Self::SuddenDeath { main_time }
            | Self::Fischer { main_time, .. }
            | Self::Japanese { main_time, .. }
            | Self::Canadian { main_time, .. } => Some(main_time.to_string()),
        }
    }

    /// Generates the SGF `OT` (Overtime) string following standard conventions.
    pub fn to_sgf_ot(&self) -> Option<String> {
        match self {
            Self::None | Self::SuddenDeath { .. } => None,
            Self::Fischer { increment, .. } => Some(format!("{increment} sec increment")),
            Self::Japanese {
                periods,
                period_time,
                ..
            } => Some(format!("{periods}x{period_time} byo-yomi")),
            Self::Canadian {
                stones,
                period_time,
                ..
            } => {
                if *period_time >= 60 && period_time % 60 == 0 {
                    let mins = period_time / 60;
                    Some(format!("{stones} stones / {mins} minutes"))
                } else {
                    Some(format!("{stones} stones / {period_time} sec"))
                }
            }
        }
    }

    /// Parses SGF `TM` and `OT` property values into a `TimeControl`.
    pub fn from_sgf(tm_str: Option<&str>, ot_str: Option<&str>) -> Self {
        let main_time: u32 = tm_str
            .and_then(|s| s.trim().parse::<f32>().ok())
            .map(|f| f.max(0.0) as u32)
            .unwrap_or(0);

        let ot = match ot_str {
            Some(s) if !s.trim().is_empty() => s.trim().to_lowercase(),
            _ => {
                return if main_time > 0 {
                    Self::SuddenDeath { main_time }
                } else {
                    Self::None
                };
            }
        };

        // Try parsing Fischer increment: e.g. "10 sec increment", "10s increment", "10s", "+10"
        if ot.contains("increment") || ot.contains("fischer") {
            let num: Option<u32> = ot
                .split_whitespace()
                .find_map(|part| part.trim_end_matches("sec").trim_end_matches('s').parse().ok());
            if let Some(inc) = num {
                return Self::Fischer {
                    main_time,
                    increment: inc,
                };
            }
        }

        // Try parsing Japanese Byo-yomi: e.g. "5x30 byo-yomi", "5x30s", "5x30"
        if ot.contains('x') {
            let mut parts = ot.split('x');
            if let (Some(p_str), Some(rest)) = (parts.next(), parts.next()) {
                let periods: Option<u32> = p_str.trim().parse().ok();
                let time_part = rest
                    .split(|c: char| !c.is_ascii_digit())
                    .next()
                    .unwrap_or("");
                let period_time: Option<u32> = time_part.parse().ok();

                if let (Some(periods), Some(period_time)) = (periods, period_time) {
                    return Self::Japanese {
                        main_time,
                        periods,
                        period_time,
                    };
                }
            }
        }

        // Try parsing Canadian: e.g. "20 stones / 5 minutes", "20/300", "20 stones / 300 sec"
        if ot.contains("stones") || ot.contains('/') || ot.contains("canadian") {
            let cleaned = ot.replace("canadian", "");
            let parts: Vec<&str> = cleaned.split('/').collect();
            if parts.len() == 2 {
                let stones: Option<u32> = parts[0]
                    .split_whitespace()
                    .find_map(|s| s.parse::<u32>().ok());

                let second_part = parts[1].trim();
                let period_time: Option<u32> = if second_part.contains("min") {
                    second_part
                        .split_whitespace()
                        .find_map(|s| s.parse::<u32>().ok())
                        .map(|m| m * 60)
                } else {
                    second_part
                        .split_whitespace()
                        .find_map(|s| s.parse::<u32>().ok())
                };

                if let (Some(stones), Some(period_time)) = (stones, period_time) {
                    return Self::Canadian {
                        main_time,
                        stones,
                        period_time,
                    };
                }
            }
        }

        if main_time > 0 {
            Self::SuddenDeath { main_time }
        } else {
            Self::None
        }
    }
}

fn format_seconds_mins(sec: u32) -> String {
    if sec >= 60 && sec % 60 == 0 {
        format!("{} min", sec / 60)
    } else if sec >= 60 {
        format!("{}m {}s", sec / 60, sec % 60)
    } else {
        format!("{sec}s")
    }
}

/// The active phase and overtime state of a player's clock.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ClockPhase {
    MainTime,
    JapaneseByoYomi {
        periods_left: u32,
        period_time_left: f32,
    },
    Canadian {
        stones_left: u32,
        time_left: f32,
    },
    Timeout,
}

/// Events emitted during clock updates (ticks).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockEvent {
    EnteredOvertime,
    ByoYomiPeriodUsed { periods_left: u32 },
    Timeout,
}

/// Manages high-precision time tracking for a single player.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerClock {
    pub time_control: TimeControl,
    pub main_time_left: f32,
    pub phase: ClockPhase,
    pub is_running: bool,
}

impl PlayerClock {
    /// Creates a new clock configured with the given time control.
    pub fn new(control: TimeControl) -> Self {
        let (main_time, phase) = match control {
            TimeControl::None => (0.0, ClockPhase::MainTime),
            TimeControl::SuddenDeath { main_time } | TimeControl::Fischer { main_time, .. } => {
                (main_time as f32, ClockPhase::MainTime)
            }
            TimeControl::Japanese {
                main_time,
                periods,
                period_time,
            } => {
                if main_time == 0 {
                    (
                        0.0,
                        ClockPhase::JapaneseByoYomi {
                            periods_left: periods,
                            period_time_left: period_time as f32,
                        },
                    )
                } else {
                    (main_time as f32, ClockPhase::MainTime)
                }
            }
            TimeControl::Canadian {
                main_time,
                stones,
                period_time,
            } => {
                if main_time == 0 {
                    (
                        0.0,
                        ClockPhase::Canadian {
                            stones_left: stones,
                            time_left: period_time as f32,
                        },
                    )
                } else {
                    (main_time as f32, ClockPhase::MainTime)
                }
            }
        };

        Self {
            time_control: control,
            main_time_left: main_time,
            phase,
            is_running: false,
        }
    }

    /// Resets the clock to initial time settings.
    pub fn reset(&mut self) {
        *self = Self::new(self.time_control);
    }

    /// Starts/resumes the clock.
    pub fn start(&mut self) {
        if self.phase != ClockPhase::Timeout && self.time_control != TimeControl::None {
            self.is_running = true;
        }
    }

    /// Pauses the clock.
    pub fn pause(&mut self) {
        self.is_running = false;
    }

    /// Advances the clock by `delta_seconds`.
    pub fn tick(&mut self, delta_seconds: f32) -> Option<ClockEvent> {
        if !self.is_running || self.phase == ClockPhase::Timeout || delta_seconds <= 0.0 {
            return None;
        }

        match &mut self.phase {
            ClockPhase::MainTime => {
                self.main_time_left -= delta_seconds;
                if self.main_time_left <= 0.0 {
                    let overshoot = -self.main_time_left;
                    self.main_time_left = 0.0;
                    self.transition_to_overtime(overshoot)
                } else {
                    None
                }
            }
            ClockPhase::JapaneseByoYomi {
                periods_left,
                period_time_left,
            } => {
                *period_time_left -= delta_seconds;
                let period_len = match self.time_control {
                    TimeControl::Japanese { period_time, .. } => period_time as f32,
                    _ => 30.0,
                };

                let mut event = None;
                while *period_time_left <= 0.0 {
                    if *periods_left > 1 {
                        *periods_left -= 1;
                        *period_time_left += period_len;
                        event = Some(ClockEvent::ByoYomiPeriodUsed {
                            periods_left: *periods_left,
                        });
                    } else {
                        *periods_left = 0;
                        *period_time_left = 0.0;
                        self.phase = ClockPhase::Timeout;
                        self.is_running = false;
                        return Some(ClockEvent::Timeout);
                    }
                }
                event
            }
            ClockPhase::Canadian {
                stones_left: _,
                time_left,
            } => {
                *time_left -= delta_seconds;
                if *time_left <= 0.0 {
                    *time_left = 0.0;
                    self.phase = ClockPhase::Timeout;
                    self.is_running = false;
                    Some(ClockEvent::Timeout)
                } else {
                    None
                }
            }
            ClockPhase::Timeout => None,
        }
    }

    /// Called when the player makes a move on the board.
    pub fn register_move(&mut self) {
        if self.phase == ClockPhase::Timeout {
            return;
        }

        match self.time_control {
            TimeControl::Fischer { increment, .. } => {
                self.main_time_left += increment as f32;
            }
            TimeControl::Japanese { period_time, .. } => {
                if let ClockPhase::JapaneseByoYomi {
                    period_time_left, ..
                } = &mut self.phase
                {
                    *period_time_left = period_time as f32;
                }
            }
            TimeControl::Canadian {
                stones,
                period_time,
                ..
            } => {
                if let ClockPhase::Canadian {
                    stones_left,
                    time_left,
                } = &mut self.phase
                {
                    if *stones_left > 1 {
                        *stones_left -= 1;
                    } else {
                        // Completed stone quota! Reset quota and time
                        *stones_left = stones;
                        *time_left = period_time as f32;
                    }
                }
            }
            _ => {}
        }
    }

    fn transition_to_overtime(&mut self, overshoot: f32) -> Option<ClockEvent> {
        match self.time_control {
            TimeControl::SuddenDeath { .. } | TimeControl::Fischer { .. } => {
                self.phase = ClockPhase::Timeout;
                self.is_running = false;
                Some(ClockEvent::Timeout)
            }
            TimeControl::Japanese {
                periods,
                period_time,
                ..
            } => {
                let p_len = period_time as f32;
                let mut periods_left = periods;
                let mut remaining_period = p_len - overshoot;

                while remaining_period <= 0.0 && periods_left > 1 {
                    periods_left -= 1;
                    remaining_period += p_len;
                }

                if remaining_period <= 0.0 {
                    self.phase = ClockPhase::Timeout;
                    self.is_running = false;
                    Some(ClockEvent::Timeout)
                } else {
                    self.phase = ClockPhase::JapaneseByoYomi {
                        periods_left,
                        period_time_left: remaining_period,
                    };
                    Some(ClockEvent::EnteredOvertime)
                }
            }
            TimeControl::Canadian {
                stones,
                period_time,
                ..
            } => {
                let rem = (period_time as f32) - overshoot;
                if rem <= 0.0 {
                    self.phase = ClockPhase::Timeout;
                    self.is_running = false;
                    Some(ClockEvent::Timeout)
                } else {
                    self.phase = ClockPhase::Canadian {
                        stones_left: stones,
                        time_left: rem,
                    };
                    Some(ClockEvent::EnteredOvertime)
                }
            }
            TimeControl::None => None,
        }
    }

    /// Whether the player has run out of all time.
    #[inline]
    pub fn is_timeout(&self) -> bool {
        self.phase == ClockPhase::Timeout
    }

    /// Whether the player is in overtime (Japanese Byo-yomi or Canadian).
    #[inline]
    pub fn is_in_overtime(&self) -> bool {
        matches!(
            self.phase,
            ClockPhase::JapaneseByoYomi { .. } | ClockPhase::Canadian { .. }
        )
    }

    /// Formats the current clock display for the user interface.
    pub fn formatted_time(&self) -> String {
        match &self.phase {
            ClockPhase::MainTime => {
                if self.time_control == TimeControl::None {
                    "∞".to_string()
                } else {
                    format_time_mm_ss(self.main_time_left)
                }
            }
            ClockPhase::JapaneseByoYomi {
                periods_left,
                period_time_left,
            } => {
                format!("{periods_left}x {}", format_time_ss(*period_time_left))
            }
            ClockPhase::Canadian {
                stones_left,
                time_left,
            } => {
                format!("{stones_left}st / {}", format_time_mm_ss(*time_left))
            }
            ClockPhase::Timeout => "00:00 (Time)".to_string(),
        }
    }

    /// Extracts `(time_left, overtime_count)` for SGF `BL`/`WL` and `OB`/`OW` properties.
    pub fn to_sgf_time_left(&self) -> (f32, Option<u32>) {
        match &self.phase {
            ClockPhase::MainTime => (self.main_time_left.max(0.0), None),
            ClockPhase::JapaneseByoYomi {
                periods_left,
                period_time_left,
            } => (*period_time_left, Some(*periods_left)),
            ClockPhase::Canadian {
                stones_left,
                time_left,
            } => (*time_left, Some(*stones_left)),
            ClockPhase::Timeout => (0.0, Some(0)),
        }
    }
}

impl Default for PlayerClock {
    fn default() -> Self {
        Self::new(TimeControl::None)
    }
}

impl fmt::Display for PlayerClock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.formatted_time())
    }
}

fn format_time_mm_ss(total_seconds: f32) -> String {
    let total = total_seconds.max(0.0).ceil() as u32;
    let mins = total / 60;
    let secs = total % 60;
    if mins >= 60 {
        let hours = mins / 60;
        let rem_mins = mins % 60;
        format!("{hours:02}:{rem_mins:02}:{secs:02}")
    } else {
        format!("{mins:02}:{secs:02}")
    }
}

fn format_time_ss(total_seconds: f32) -> String {
    let total = total_seconds.max(0.0).ceil() as u32;
    let mins = total / 60;
    let secs = total % 60;
    if mins > 0 {
        format!("{mins}:{secs:02}s")
    } else {
        format!("{secs}s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sudden_death_timeout() {
        let mut clock = PlayerClock::new(TimeControl::SuddenDeath { main_time: 10 });
        assert_eq!(clock.formatted_time(), "00:10");
        clock.start();

        assert_eq!(clock.tick(4.0), None);
        assert_eq!(clock.formatted_time(), "00:06");

        let event = clock.tick(6.5);
        assert_eq!(event, Some(ClockEvent::Timeout));
        assert!(clock.is_timeout());
        assert_eq!(clock.formatted_time(), "00:00 (Time)");
    }

    #[test]
    fn test_fischer_increment() {
        let mut clock = PlayerClock::new(TimeControl::Fischer {
            main_time: 10,
            increment: 5,
        });
        clock.start();
        clock.tick(3.0);
        assert_eq!(clock.main_time_left, 7.0);

        clock.register_move();
        assert_eq!(clock.main_time_left, 12.0);
    }

    #[test]
    fn test_japanese_byoyomi() {
        let mut clock = PlayerClock::new(TimeControl::Japanese {
            main_time: 5,
            periods: 3,
            period_time: 30,
        });
        clock.start();

        // Main time runs out
        let ev1 = clock.tick(5.5);
        assert_eq!(ev1, Some(ClockEvent::EnteredOvertime));
        assert!(clock.is_in_overtime());

        // First period countdown
        clock.tick(10.0);
        assert_eq!(clock.formatted_time(), "3x 20s");

        // Move played restores period
        clock.register_move();
        assert_eq!(clock.formatted_time(), "3x 30s");

        // Exhaust first period
        let ev2 = clock.tick(31.0);
        assert_eq!(
            ev2,
            Some(ClockEvent::ByoYomiPeriodUsed { periods_left: 2 })
        );
        assert_eq!(clock.formatted_time(), "2x 29s");

        // Exhaust second period
        let ev3 = clock.tick(30.0);
        assert_eq!(
            ev3,
            Some(ClockEvent::ByoYomiPeriodUsed { periods_left: 1 })
        );

        // Exhaust last period -> Timeout
        let ev4 = clock.tick(30.0);
        assert_eq!(ev4, Some(ClockEvent::Timeout));
        assert!(clock.is_timeout());
    }

    #[test]
    fn test_canadian_overtime() {
        let mut clock = PlayerClock::new(TimeControl::Canadian {
            main_time: 2,
            stones: 3,
            period_time: 60,
        });
        clock.start();
        clock.tick(2.5);
        assert!(clock.is_in_overtime());

        clock.tick(10.0);
        assert_eq!(clock.formatted_time(), "3st / 00:50");

        clock.register_move(); // stone 1
        assert_eq!(clock.formatted_time(), "2st / 00:50");

        clock.register_move(); // stone 2
        assert_eq!(clock.formatted_time(), "1st / 00:50");

        clock.register_move(); // stone 3 (quota complete!)
        assert_eq!(clock.formatted_time(), "3st / 01:00");
    }

    #[test]
    fn test_sgf_ot_parsing_and_formatting() {
        let tc1 = TimeControl::from_sgf(Some("1800"), Some("5x30 byo-yomi"));
        assert_eq!(
            tc1,
            TimeControl::Japanese {
                main_time: 1800,
                periods: 5,
                period_time: 30
            }
        );
        assert_eq!(tc1.to_sgf_tm(), Some("1800".to_string()));
        assert_eq!(tc1.to_sgf_ot(), Some("5x30 byo-yomi".to_string()));

        let tc2 = TimeControl::from_sgf(Some("600"), Some("10 sec increment"));
        assert_eq!(
            tc2,
            TimeControl::Fischer {
                main_time: 600,
                increment: 10
            }
        );

        let tc3 = TimeControl::from_sgf(Some("0"), Some("20 stones / 5 minutes"));
        assert_eq!(
            tc3,
            TimeControl::Canadian {
                main_time: 0,
                stones: 20,
                period_time: 300
            }
        );
    }
}
