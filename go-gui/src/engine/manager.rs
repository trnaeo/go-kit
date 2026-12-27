use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use libgo_engine::{Engine, EngineConfig, EngineHandle, GtpCommand, GtpResponse};

use crate::config::EngineProfile;

/// Identifier for an active engine process slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum EngineSlot {
    #[default]
    General,
    Black,
    White,
}

impl EngineSlot {
    pub fn label(self) -> &'static str {
        match self {
            Self::General => "GEN",
            Self::Black => "BLK",
            Self::White => "WHT",
        }
    }
}

/// Status of an external Go engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineStatus {
    Disconnected,
    #[allow(dead_code)]
    Connecting,
    Idle,
    Thinking,
    Error(String),
}

/// A direction-tagged log entry for the raw GTP console.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GtpLogEntry {
    /// Slot identifier (optional).
    pub slot: Option<EngineSlot>,
    /// Direction: true = GUI -> Engine (Sent), false = Engine -> GUI (Received)
    pub is_outgoing: bool,
    /// Timestamp relative to engine start.
    pub timestamp_ms: u64,
    /// Text of the command or response line.
    pub line: String,
}

/// Bookkeeping for the `genmove` replies still expected from one engine.
///
/// GTP answers commands in order but without naming them, so a move reply can only be
/// attributed by counting. Replies requested before the engine was re-synced to another
/// position are stale and must not be played.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct MoveReplyTracker {
    pending: u32,
    stale: u32,
}

impl MoveReplyTracker {
    fn requested(&mut self) {
        self.pending += 1;
    }

    /// Marks every reply that is still outstanding as stale.
    fn invalidate(&mut self) {
        self.stale = self.pending;
    }

    /// Whether a move for the current position is still being computed.
    fn awaits_current_move(&self) -> bool {
        self.pending > self.stale
    }

    /// Accounts for one move reply and returns whether it belongs to the current position.
    fn received(&mut self) -> bool {
        self.pending = self.pending.saturating_sub(1);
        if self.stale > 0 {
            self.stale -= 1;
            false
        } else {
            true
        }
    }
}

/// Running process descriptor for an active engine slot.
struct ActiveProcess {
    handle: EngineHandle,
    command_tx: Sender<GtpCommand>,
    response_rx: Arc<Mutex<Receiver<GtpResponse>>>,
    status: EngineStatus,
    move_replies: MoveReplyTracker,
    #[allow(dead_code)]
    profile_index: usize,
    profile_name: String,
    #[allow(dead_code)]
    start_time: Instant,
}

/// Manager handling process lifecycle, communication channels, and console logs for multiple active Go engines.
pub struct EngineManager {
    processes: HashMap<EngineSlot, ActiveProcess>,
    logs: Vec<GtpLogEntry>,
    is_continuous_analyzing: bool,
    active_profile_index: Option<usize>,
    global_start_time: Instant,
    debug_logging: bool,
    next_query_id: u32,
}

impl Default for EngineManager {
    fn default() -> Self {
        Self::new()
    }
}

impl EngineManager {
    pub fn new() -> Self {
        Self {
            processes: HashMap::new(),
            logs: Vec::new(),
            is_continuous_analyzing: false,
            active_profile_index: None,
            global_start_time: Instant::now(),
            debug_logging: false,
            next_query_id: 1,
        }
    }

    /// Sets whether verbose GTP debug logging is enabled.
    pub fn set_debug_logging(&mut self, enabled: bool) {
        self.debug_logging = enabled;
    }

    /// Returns the current status of an engine slot (or Disconnected if not running).
    pub fn status(&self, slot: EngineSlot) -> EngineStatus {
        self.processes
            .get(&slot)
            .map(|p| p.status.clone())
            .unwrap_or(EngineStatus::Disconnected)
    }

    /// Handles disconnection or unexpected termination of an engine process.
    pub fn notify_disconnected(&mut self, slot: EngineSlot) {
        if let Some(proc) = self.processes.get_mut(&slot) {
            proc.status = EngineStatus::Error("Process exited".to_string());
            let name = proc.profile_name.clone();
            self.add_log(
                Some(slot),
                false,
                format!(
                    "? [{}] Engine '{name}' process terminated or exited",
                    slot.label()
                ),
            );
        }
        if slot == EngineSlot::General {
            self.is_continuous_analyzing = false;
        }
    }

    /// Sets the status of an engine slot.
    pub fn set_status(&mut self, slot: EngineSlot, status: EngineStatus) {
        if let Some(proc) = self.processes.get_mut(&slot) {
            proc.status = status;
        }
    }

    /// Returns whether any engine process is currently running.
    #[allow(dead_code)]
    pub fn is_running(&mut self) -> bool {
        self.is_any_running()
    }

    /// Returns whether a specific engine slot is currently running.
    pub fn is_slot_running(&mut self, slot: EngineSlot) -> bool {
        if let Some(proc) = self.processes.get_mut(&slot) {
            proc.handle.is_running()
        } else {
            false
        }
    }

    /// Returns whether any engine process is currently running.
    pub fn is_any_running(&mut self) -> bool {
        for proc in self.processes.values_mut() {
            if proc.handle.is_running() {
                return true;
            }
        }
        false
    }

    /// Returns whether any engine process is currently active/connected.
    pub fn is_any_active(&self) -> bool {
        self.processes.values().any(|p| {
            matches!(
                p.status,
                EngineStatus::Idle | EngineStatus::Thinking | EngineStatus::Connecting
            )
        })
    }

    /// Returns whether continuous AI analysis is currently enabled.
    pub fn is_continuous_analyzing(&self) -> bool {
        self.is_continuous_analyzing
    }

    /// Sets continuous analysis flag.
    pub fn set_continuous_analyzing(&mut self, active: bool) {
        self.is_continuous_analyzing = active;
    }

    /// Returns the profile index for the active general engine.
    #[allow(dead_code)]
    pub fn active_profile_index(&self) -> Option<usize> {
        self.active_profile_index
            .or_else(|| {
                self.processes
                    .get(&EngineSlot::General)
                    .map(|p| p.profile_index)
            })
            .or_else(|| {
                self.processes
                    .get(&EngineSlot::Black)
                    .map(|p| p.profile_index)
            })
            .or_else(|| {
                self.processes
                    .get(&EngineSlot::White)
                    .map(|p| p.profile_index)
            })
    }

    /// Returns the profile name for the primary running engine.
    pub fn active_profile_name(&self) -> Option<String> {
        self.processes
            .get(&EngineSlot::General)
            .map(|p| p.profile_name.clone())
            .or_else(|| {
                self.processes
                    .get(&EngineSlot::Black)
                    .map(|p| p.profile_name.clone())
            })
            .or_else(|| {
                self.processes
                    .get(&EngineSlot::White)
                    .map(|p| p.profile_name.clone())
            })
    }

    /// Sets the primary active profile index.
    #[allow(dead_code)]
    pub fn set_active_profile_index(&mut self, idx: Option<usize>) {
        self.active_profile_index = idx;
    }

    /// Returns the profile name running in a slot.
    pub fn profile_name(&self, slot: EngineSlot) -> Option<&str> {
        self.processes.get(&slot).map(|p| p.profile_name.as_str())
    }

    /// Returns all active slot identifiers.
    pub fn active_slots(&self) -> Vec<EngineSlot> {
        self.processes.keys().copied().collect()
    }

    /// Returns a slice of the GTP communication logs for the console.
    #[allow(dead_code)]
    pub fn logs(&self) -> &[GtpLogEntry] {
        &self.logs
    }

    /// Returns a clone of the response receiver for a specific slot.
    pub fn response_receiver(&self, slot: EngineSlot) -> Option<Arc<Mutex<Receiver<GtpResponse>>>> {
        self.processes.get(&slot).map(|p| p.response_rx.clone())
    }

    /// Launches a Go engine subprocess in the specified slot.
    pub fn start_slot(
        &mut self,
        slot: EngineSlot,
        profile_index: usize,
        profile: &EngineProfile,
    ) -> Result<(), String> {
        // Stop any existing process in this slot
        self.stop_slot(slot);

        let mut config = EngineConfig::new(&profile.executable)
            .debug_logging(self.debug_logging)
            .debug_label(slot.label());
        if !profile.args.trim().is_empty() {
            for arg in profile.args.split_whitespace() {
                config = config.arg(arg);
            }
        }
        if let Some(ref dir) = profile.working_dir {
            config = config.working_dir(dir);
        }

        let start_time = Instant::now();
        self.active_profile_index = Some(profile_index);

        match Engine::with_config(config) {
            Ok(engine) => {
                let (handle, cmd_tx, resp_rx) = engine.split();
                let active = ActiveProcess {
                    handle,
                    command_tx: cmd_tx,
                    response_rx: Arc::new(Mutex::new(resp_rx)),
                    status: EngineStatus::Idle,
                    move_replies: MoveReplyTracker::default(),
                    profile_index,
                    profile_name: profile.name.clone(),
                    start_time,
                };
                self.processes.insert(slot, active);
                self.add_log(
                    Some(slot),
                    false,
                    format!(
                        "--- [{}] Engine '{}' started successfully ---",
                        slot.label(),
                        profile.name
                    ),
                );
                Ok(())
            }
            Err(e) => {
                let err_msg = format!(
                    "Failed to start [{}] engine '{}': {e}",
                    slot.label(),
                    profile.name
                );
                self.add_log(Some(slot), false, format!("--- Error: {err_msg} ---"));
                Err(err_msg)
            }
        }
    }

    /// Convenience starter for single/general engine mode.
    pub fn start(&mut self, profile_index: usize, profile: &EngineProfile) -> Result<(), String> {
        self.start_slot(EngineSlot::General, profile_index, profile)
    }

    /// Gracefully shuts down the engine process in a specific slot.
    pub fn stop_slot(&mut self, slot: EngineSlot) {
        if let Some(mut proc) = self.processes.remove(&slot) {
            let _ = proc.command_tx.send(GtpCommand::Quit);
            let _ = proc.handle.shutdown();
            self.add_log(
                Some(slot),
                false,
                format!("--- [{}] Engine stopped ---", slot.label()),
            );
        }
    }

    /// Gracefully shuts down all active Go engine subprocesses.
    #[allow(dead_code)]
    pub fn stop(&mut self) {
        self.stop_all();
    }

    /// Gracefully shuts down all active Go engine subprocesses.
    pub fn stop_all(&mut self) {
        let slots: Vec<EngineSlot> = self.processes.keys().copied().collect();
        for slot in slots {
            self.stop_slot(slot);
        }
        self.is_continuous_analyzing = false;
    }

    /// Sends a typed `GtpCommand` to a specific engine slot and logs it.
    pub fn send_slot_command(&mut self, slot: EngineSlot, cmd: GtpCommand) -> Result<(), String> {
        let cmd_text = cmd.to_string();
        let is_genmove = matches!(cmd, GtpCommand::GenMove(_));
        if let Some(proc) = self.processes.get_mut(&slot) {
            proc.command_tx
                .send(cmd)
                .map_err(|e| format!("Failed to send GTP command: {e}"))?;
            if is_genmove {
                proc.move_replies.requested();
                proc.status = EngineStatus::Thinking;
            }
            self.add_log(Some(slot), true, cmd_text);
            Ok(())
        } else {
            Err(format!("Engine slot [{}] is not running", slot.label()))
        }
    }

    /// Sends a command tagged with a fresh GTP id and returns that id. The engine repeats the
    /// id in its reply (`=<id> ...`), which is the only way to tell which command a reply
    /// answers; without it, a reply like `B6` is indistinguishable from a generated move.
    pub fn send_slot_query(&mut self, slot: EngineSlot, cmd: GtpCommand) -> Result<u32, String> {
        let id = self.next_query_id;
        self.next_query_id = self.next_query_id.wrapping_add(1).max(1);

        // The engine channel carries bare commands, so the id travels as the leading token
        let tagged = GtpCommand::Custom {
            name: id.to_string(),
            args: cmd
                .to_string()
                .split_whitespace()
                .map(String::from)
                .collect(),
        };
        self.send_slot_command(slot, tagged)?;
        Ok(id)
    }

    /// Whether the slot is still computing a move for the current position.
    pub fn awaits_move(&self, slot: EngineSlot) -> bool {
        self.processes
            .get(&slot)
            .is_some_and(|p| p.move_replies.awaits_current_move())
    }

    /// Call when the engine is re-synced to another position: moves it is still computing
    /// were requested for the old position and will be discarded when they arrive.
    pub fn invalidate_pending_moves(&mut self, slot: EngineSlot) {
        if let Some(proc) = self.processes.get_mut(&slot) {
            proc.move_replies.invalidate();
        }
    }

    /// Accounts for a move reply from the slot and updates its status. Returns `false` if
    /// the move was requested for a position the engine has since been synced away from.
    pub fn accept_move_reply(&mut self, slot: EngineSlot) -> bool {
        let Some(proc) = self.processes.get_mut(&slot) else {
            return true;
        };
        let is_current = proc.move_replies.received();
        proc.status = if proc.move_replies.pending > 0 {
            EngineStatus::Thinking
        } else {
            EngineStatus::Idle
        };
        is_current
    }

    /// Forgets all outstanding move replies of the slot. An error reply cannot be attributed
    /// to a command, so after one the count is no longer reliable.
    pub fn reset_move_replies(&mut self, slot: EngineSlot) {
        if let Some(proc) = self.processes.get_mut(&slot) {
            proc.move_replies = MoveReplyTracker::default();
        }
    }

    /// Sends a typed `GtpCommand` to the General slot (or first available running slot).
    #[allow(dead_code)]
    pub fn send_command(&mut self, cmd: GtpCommand) -> Result<(), String> {
        if self.processes.contains_key(&EngineSlot::General) {
            self.send_slot_command(EngineSlot::General, cmd)
        } else if let Some(&slot) = self.processes.keys().next() {
            self.send_slot_command(slot, cmd)
        } else {
            Err("No engine is running".to_string())
        }
    }

    /// Broadcasts a command to all running engine slots (e.g. BoardSize, ClearBoard, Play).
    pub fn broadcast_command(&mut self, cmd: GtpCommand) {
        let slots: Vec<EngineSlot> = self.processes.keys().copied().collect();
        for slot in slots {
            let _ = self.send_slot_command(slot, cmd.clone());
        }
    }

    /// Sends a raw GTP string command line to a specific engine slot.
    pub fn send_slot_raw(&mut self, slot: EngineSlot, raw_cmd: &str) -> Result<(), String> {
        let trimmed = raw_cmd.trim();
        if trimmed.is_empty() {
            return Ok(());
        }

        if let Ok(cmd_line) = libgo_gtp::parse_command_str(trimmed) {
            self.send_slot_command(slot, cmd_line.command)
        } else {
            let mut parts = trimmed.split_whitespace();
            if let Some(name) = parts.next() {
                let args: Vec<String> = parts.map(String::from).collect();
                self.send_slot_command(
                    slot,
                    GtpCommand::Custom {
                        name: name.to_string(),
                        args,
                    },
                )
            } else {
                Ok(())
            }
        }
    }

    /// Sends a raw GTP string command line to the primary engine.
    pub fn send_raw_str(&mut self, raw_cmd: &str) -> Result<(), String> {
        if self.processes.contains_key(&EngineSlot::General) {
            self.send_slot_raw(EngineSlot::General, raw_cmd)
        } else if let Some(&slot) = self.processes.keys().next() {
            self.send_slot_raw(slot, raw_cmd)
        } else {
            Err("No engine is running".to_string())
        }
    }

    /// Logs an incoming or outgoing GTP line.
    pub fn add_log(&mut self, slot: Option<EngineSlot>, is_outgoing: bool, line: String) {
        let timestamp_ms = self.global_start_time.elapsed().as_millis() as u64;

        self.logs.push(GtpLogEntry {
            slot,
            is_outgoing,
            timestamp_ms,
            line,
        });

        // Limit log size to prevent unbounded memory growth
        if self.logs.len() > 1000 {
            self.logs.drain(0..200);
        }
    }

    /// Returns log entries filtered by an optional target engine slot.
    pub fn logs_filtered(&self, slot_filter: Option<EngineSlot>) -> Vec<&GtpLogEntry> {
        if let Some(target_slot) = slot_filter {
            self.logs
                .iter()
                .filter(|log| log.slot == Some(target_slot) || log.slot.is_none())
                .collect()
        } else {
            self.logs.iter().collect()
        }
    }

    /// Returns true if the engine in the specified slot appears to be KataGo / LeelaZero supporting rich analysis.
    pub fn is_katago_slot(&self, slot: EngineSlot) -> bool {
        if let Some(proc) = self.processes.get(&slot) {
            let name_lower = proc.profile_name.to_lowercase();
            name_lower.contains("kata") || name_lower.contains("lz") || name_lower.contains("leela")
        } else {
            false
        }
    }

    /// Clears the console logs.
    pub fn clear_logs(&mut self) {
        self.logs.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_log_filtering_by_slot() {
        let mut mgr = EngineManager::new();
        mgr.add_log(Some(EngineSlot::General), true, "version".to_string());
        mgr.add_log(Some(EngineSlot::General), false, "1.14.0".to_string());
        mgr.add_log(Some(EngineSlot::Black), true, "genmove B".to_string());
        mgr.add_log(Some(EngineSlot::Black), false, "D4".to_string());
        mgr.add_log(Some(EngineSlot::White), true, "genmove W".to_string());
        mgr.add_log(Some(EngineSlot::White), false, "Q16".to_string());
        mgr.add_log(None, false, "system broadcast".to_string());

        // All logs
        let all = mgr.logs_filtered(None);
        assert_eq!(all.len(), 7);

        // General / Analysis only
        let gen_logs = mgr.logs_filtered(Some(EngineSlot::General));
        assert_eq!(gen_logs.len(), 3); // 2 General + 1 None

        // Black only
        let blk_logs = mgr.logs_filtered(Some(EngineSlot::Black));
        assert_eq!(blk_logs.len(), 3); // 2 Black + 1 None

        // White only
        let wht_logs = mgr.logs_filtered(Some(EngineSlot::White));
        assert_eq!(wht_logs.len(), 3); // 2 White + 1 None

        // Clear logs
        mgr.clear_logs();
        assert!(mgr.logs_filtered(None).is_empty());
    }

    #[test]
    fn test_move_reply_tracker_discards_moves_for_an_old_position() {
        let mut tracker = MoveReplyTracker::default();
        assert!(!tracker.awaits_current_move());

        // A move is requested, then the engine is synced to another position (e.g. new game)
        tracker.requested();
        assert!(tracker.awaits_current_move());
        tracker.invalidate();
        assert!(!tracker.awaits_current_move());

        // A second move is requested for the new position before the first reply arrived
        tracker.requested();
        assert!(tracker.awaits_current_move());

        assert!(
            !tracker.received(),
            "first reply belongs to the old position"
        );
        assert!(tracker.awaits_current_move());
        assert!(
            tracker.received(),
            "second reply belongs to the current position"
        );
        assert!(!tracker.awaits_current_move());

        // A move reply nobody was waiting for is still accepted
        assert!(tracker.received());
        assert_eq!(tracker, MoveReplyTracker::default());
    }

    #[test]
    fn test_engine_manager_status_defaults() {
        let mgr = EngineManager::new();
        assert!(!mgr.is_any_active());
        assert_eq!(mgr.status(EngineSlot::General), EngineStatus::Disconnected);
        assert_eq!(mgr.status(EngineSlot::Black), EngineStatus::Disconnected);
        assert_eq!(mgr.status(EngineSlot::White), EngineStatus::Disconnected);
    }
}
