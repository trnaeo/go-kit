use go_board_widget::{
    BoardData, BoardSize, Marker as WidgetMarker, Point as WidgetPoint,
    StoneColor as WidgetStoneColor,
};
use libgo_core::board::IllegalMoveError;
use libgo_core::color::{Color as CoreColor, Move as CoreMove};
use libgo_core::coord::Point as CorePoint;
use libgo_core::game::{ClockEvent, Game, Game9, Game13, Game19, PlayerClock, TimeControl};
use libgo_core::rules::RuleSet;
use libgo_core::sgf::{SgfParseError, parse_sgf, serialize_sgf};
use libgo_core::tree::{GameTree, NodeId, PropertyKey, PropertyValue};

use crate::util::coord::{core_to_widget, widget_to_core};

/// Represents whether a player slot is controlled by a human or an automated GTP engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayerController {
    Human,
    Engine(usize), // Index of the engine profile in `AppConfig.engines`
}

/// Metadata and controller setting for a single player (Black or White).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerInfo {
    pub name: String,
    pub rank: String,
    pub controller: PlayerController,
}

impl PlayerInfo {
    pub fn new(
        name: impl Into<String>,
        rank: impl Into<String>,
        controller: PlayerController,
    ) -> Self {
        Self {
            name: name.into(),
            rank: rank.into(),
            controller,
        }
    }
}

/// Inner enum wrapping the fixed-size board game instances from `libgo_core`.
#[derive(Debug, Clone)]
enum ActiveGameInner {
    Size9(Game9),
    Size13(Game13),
    Size19(Game19),
}

/// Encapsulates the active game state, bridging `libgo_core` rules, board state,
/// tree navigation, SGF properties (`SZ`, `KM`, `HA`, `RU`, `PB`, `PW`, `BR`, `WR`, `TM`, `OT`), and widget representations.
#[derive(Debug, Clone)]
pub struct ActiveGame {
    inner: ActiveGameInner,
    pub player_black: PlayerInfo,
    pub player_white: PlayerInfo,
}

impl Default for ActiveGame {
    fn default() -> Self {
        Self::new(19, RuleSet::default(), 6.5)
    }
}

impl ActiveGame {
    /// Creates a new game with the given board size, ruleset, and komi.
    pub fn new(size: u8, ruleset: RuleSet, komi: f32) -> Self {
        Self::with_time_control(size, ruleset, komi, TimeControl::default())
    }

    /// Creates a new game with the given board size, ruleset, komi, and time control.
    pub fn with_time_control(
        size: u8,
        ruleset: RuleSet,
        komi: f32,
        time_control: TimeControl,
    ) -> Self {
        let inner = match size {
            9 => ActiveGameInner::Size9(
                Game::with_rules(ruleset, komi).with_time_control(time_control),
            ),
            13 => ActiveGameInner::Size13(
                Game::with_rules(ruleset, komi).with_time_control(time_control),
            ),
            _ => ActiveGameInner::Size19(
                Game::with_rules(ruleset, komi).with_time_control(time_control),
            ),
        };

        let mut game = Self {
            inner,
            player_black: PlayerInfo::new("Black", "", PlayerController::Human),
            player_white: PlayerInfo::new("White", "", PlayerController::Human),
        };
        game.sync_game_info_to_sgf();
        game
    }

    /// Initializes a game from an existing `GameTree` AST.
    pub fn from_tree(tree: GameTree) -> Self {
        let size = tree
            .root()
            .get_property_str(&PropertyKey::SZ)
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(19);

        let pb = tree
            .root()
            .get_property_str(&PropertyKey::PB)
            .unwrap_or("Black")
            .to_string();
        let br = tree
            .root()
            .get_property_str(&PropertyKey::BR)
            .unwrap_or("")
            .to_string();
        let pw = tree
            .root()
            .get_property_str(&PropertyKey::PW)
            .unwrap_or("White")
            .to_string();
        let wr = tree
            .root()
            .get_property_str(&PropertyKey::WR)
            .unwrap_or("")
            .to_string();

        let komi = tree
            .root()
            .get_property_str(&PropertyKey::KM)
            .and_then(|s| s.parse::<f32>().ok())
            .unwrap_or(6.5);

        let ruleset_str = tree
            .root()
            .get_property_str(&PropertyKey::RU)
            .unwrap_or("Japanese");
        let ruleset = if ruleset_str.eq_ignore_ascii_case("chinese") {
            RuleSet::Chinese
        } else {
            RuleSet::Japanese
        };

        let player_black = PlayerInfo::new(pb, br, PlayerController::Human);
        let player_white = PlayerInfo::new(pw, wr, PlayerController::Human);

        let mut inner = match size {
            9 => ActiveGameInner::Size9(Game9::from_tree(tree)),
            13 => ActiveGameInner::Size13(Game13::from_tree(tree)),
            _ => ActiveGameInner::Size19(Game19::from_tree(tree)),
        };

        match &mut inner {
            ActiveGameInner::Size9(g) => {
                g.komi = komi;
                g.ruleset = ruleset;
            }
            ActiveGameInner::Size13(g) => {
                g.komi = komi;
                g.ruleset = ruleset;
            }
            ActiveGameInner::Size19(g) => {
                g.komi = komi;
                g.ruleset = ruleset;
            }
        }

        Self {
            inner,
            player_black,
            player_white,
        }
    }

    /// Parses an SGF string and initializes the game.
    pub fn from_sgf(sgf_str: &str) -> Result<Self, SgfParseError> {
        let tree = parse_sgf(sgf_str)?;
        Ok(Self::from_tree(tree))
    }

    /// Serializes the underlying `GameTree` to standard SGF FF[4] text format.
    pub fn to_sgf(&self) -> String {
        serialize_sgf(self.tree())
    }

    /// Returns the black player info.
    pub fn player_black(&self) -> &PlayerInfo {
        &self.player_black
    }

    /// Returns the white player info.
    pub fn player_white(&self) -> &PlayerInfo {
        &self.player_white
    }

    /// Returns the player info for the given color.
    pub fn player_info(&self, color: WidgetStoneColor) -> &PlayerInfo {
        match color {
            WidgetStoneColor::Black => &self.player_black,
            WidgetStoneColor::White => &self.player_white,
        }
    }

    /// Updates black player information and synchronizes SGF root properties.
    pub fn set_player_black(&mut self, info: PlayerInfo) {
        self.player_black = info;
        self.sync_game_info_to_sgf();
    }

    /// Updates white player information and synchronizes SGF root properties.
    pub fn set_player_white(&mut self, info: PlayerInfo) {
        self.player_white = info;
        self.sync_game_info_to_sgf();
    }

    /// Returns the handicap stone count recorded on root.
    pub fn handicap(&self) -> u32 {
        self.tree()
            .root()
            .get_property_str(&PropertyKey::HA)
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0)
    }

    /// Sets the handicap stone count and updates SGF properties.
    pub fn set_handicap(&mut self, handicap: u32) {
        let root_id = self.tree().root;
        let root_node = &mut self.tree_mut().nodes[root_id.0];
        if handicap > 0 {
            root_node.set_property(PropertyKey::HA, PropertyValue::Single(handicap.to_string()));
        } else {
            root_node.properties.retain(|(k, _)| *k != PropertyKey::HA);
        }
    }

    /// Returns the current ruleset name (`Japanese`, `Chinese`, etc.).
    pub fn ruleset_name(&self) -> String {
        if let Some(ru) = self.tree().root().get_property_str(&PropertyKey::RU) {
            ru.to_string()
        } else {
            match &self.inner {
                ActiveGameInner::Size9(g) => g.ruleset.to_string(),
                ActiveGameInner::Size13(g) => g.ruleset.to_string(),
                ActiveGameInner::Size19(g) => g.ruleset.to_string(),
            }
        }
    }

    /// Sets the ruleset and updates SGF root properties.
    pub fn set_ruleset(&mut self, ruleset_str: &str) {
        let rule_enum = RuleSet::from_sgf_str(ruleset_str);
        match &mut self.inner {
            ActiveGameInner::Size9(g) => g.ruleset = rule_enum,
            ActiveGameInner::Size13(g) => g.ruleset = rule_enum,
            ActiveGameInner::Size19(g) => g.ruleset = rule_enum,
        }
        let root_id = self.tree().root;
        let root_node = &mut self.tree_mut().nodes[root_id.0];
        root_node.set_property(
            PropertyKey::RU,
            PropertyValue::Single(rule_enum.to_string()),
        );
    }

    /// Sets the komi points and updates SGF root properties.
    pub fn set_komi(&mut self, komi: f32) {
        match &mut self.inner {
            ActiveGameInner::Size9(g) => g.komi = komi,
            ActiveGameInner::Size13(g) => g.komi = komi,
            ActiveGameInner::Size19(g) => g.komi = komi,
        }
        let root_id = self.tree().root;
        let root_node = &mut self.tree_mut().nodes[root_id.0];
        root_node.set_property(PropertyKey::KM, PropertyValue::Single(format!("{komi:.1}")));
    }

    /// Resizes the board, initializing a clean new board of the requested dimension with existing rules/players.
    pub fn resize_board(&mut self, size: u8) {
        let current_size = self.board_size() as u8;
        if current_size == size {
            return;
        }
        let komi = self.komi();
        let rule_enum = match &self.inner {
            ActiveGameInner::Size9(g) => g.ruleset,
            ActiveGameInner::Size13(g) => g.ruleset,
            ActiveGameInner::Size19(g) => g.ruleset,
        };
        let inner = match size {
            9 => ActiveGameInner::Size9(Game::with_rules(rule_enum, komi)),
            13 => ActiveGameInner::Size13(Game::with_rules(rule_enum, komi)),
            _ => ActiveGameInner::Size19(Game::with_rules(rule_enum, komi)),
        };
        self.inner = inner;
        self.sync_game_info_to_sgf();
    }

    /// Synchronizes current player names, ranks, board size, komi, handicap, and ruleset with the SGF root node.
    pub fn sync_game_info_to_sgf(&mut self) {
        let root_id = self.tree().root;
        let size = self.board_size();
        let komi = self.komi();
        let ruleset = self.ruleset_name();
        let pb_name = self.player_black.name.clone();
        let pb_rank = self.player_black.rank.clone();
        let pw_name = self.player_white.name.clone();
        let pw_rank = self.player_white.rank.clone();

        let root_node = &mut self.tree_mut().nodes[root_id.0];

        root_node.set_property(PropertyKey::SZ, PropertyValue::Single(size.to_string()));
        root_node.set_property(PropertyKey::KM, PropertyValue::Single(format!("{komi:.1}")));
        root_node.set_property(PropertyKey::RU, PropertyValue::Single(ruleset));

        root_node.set_property(PropertyKey::PB, PropertyValue::Single(pb_name));
        if !pb_rank.is_empty() {
            root_node.set_property(PropertyKey::BR, PropertyValue::Single(pb_rank));
        } else {
            root_node.properties.retain(|(k, _)| *k != PropertyKey::BR);
        }

        root_node.set_property(PropertyKey::PW, PropertyValue::Single(pw_name));
        if !pw_rank.is_empty() {
            root_node.set_property(PropertyKey::WR, PropertyValue::Single(pw_rank));
        } else {
            root_node.properties.retain(|(k, _)| *k != PropertyKey::WR);
        }
    }

    /// Alias for backwards compatibility.
    #[allow(dead_code)]
    pub fn sync_player_metadata_to_sgf(&mut self) {
        self.sync_game_info_to_sgf();
    }

    /// Returns the board size (e.g. 19, 13, 9).
    pub fn board_size(&self) -> usize {
        match &self.inner {
            ActiveGameInner::Size9(_) => 9,
            ActiveGameInner::Size13(_) => 13,
            ActiveGameInner::Size19(_) => 19,
        }
    }

    /// Returns the komi setting.
    pub fn komi(&self) -> f32 {
        match &self.inner {
            ActiveGameInner::Size9(g) => g.komi,
            ActiveGameInner::Size13(g) => g.komi,
            ActiveGameInner::Size19(g) => g.komi,
        }
    }

    /// Returns an immutable reference to the `GameTree`.
    pub fn tree(&self) -> &GameTree {
        match &self.inner {
            ActiveGameInner::Size9(g) => g.tree(),
            ActiveGameInner::Size13(g) => g.tree(),
            ActiveGameInner::Size19(g) => g.tree(),
        }
    }

    /// Returns a mutable reference to the `GameTree`.
    pub fn tree_mut(&mut self) -> &mut GameTree {
        match &mut self.inner {
            ActiveGameInner::Size9(g) => g.tree_mut(),
            ActiveGameInner::Size13(g) => g.tree_mut(),
            ActiveGameInner::Size19(g) => g.tree_mut(),
        }
    }

    /// Returns current player's color to move.
    pub fn current_turn(&self) -> WidgetStoneColor {
        let core_color = match &self.inner {
            ActiveGameInner::Size9(g) => g.board.turn,
            ActiveGameInner::Size13(g) => g.board.turn,
            ActiveGameInner::Size19(g) => g.board.turn,
        };
        match core_color {
            CoreColor::Black => WidgetStoneColor::Black,
            CoreColor::White => WidgetStoneColor::White,
        }
    }

    /// Returns captured stones count: `(captured_by_black, captured_by_white)`.
    pub fn captures(&self) -> (u32, u32) {
        match &self.inner {
            ActiveGameInner::Size9(g) => (g.board.prisoners_black, g.board.prisoners_white),
            ActiveGameInner::Size13(g) => (g.board.prisoners_black, g.board.prisoners_white),
            ActiveGameInner::Size19(g) => (g.board.prisoners_black, g.board.prisoners_white),
        }
    }

    /// Plays a stone at the specified widget coordinate.
    pub fn play_at(&mut self, point: WidgetPoint) -> Result<(), IllegalMoveError> {
        let core_pt = widget_to_core(point);
        let mv = CoreMove::Place(core_pt);
        match &mut self.inner {
            ActiveGameInner::Size9(g) => {
                g.play_move(mv)?;
            }
            ActiveGameInner::Size13(g) => {
                g.play_move(mv)?;
            }
            ActiveGameInner::Size19(g) => {
                g.play_move(mv)?;
            }
        };
        Ok(())
    }

    /// Passes the current turn.
    pub fn pass(&mut self) -> Result<(), IllegalMoveError> {
        match &mut self.inner {
            ActiveGameInner::Size9(g) => {
                g.pass()?;
            }
            ActiveGameInner::Size13(g) => {
                g.pass()?;
            }
            ActiveGameInner::Size19(g) => {
                g.pass()?;
            }
        };
        Ok(())
    }

    /// Resigns the game for the given player.
    pub fn resign(&mut self, player: WidgetStoneColor) {
        let core_color = match player {
            WidgetStoneColor::Black => CoreColor::Black,
            WidgetStoneColor::White => CoreColor::White,
        };
        match &mut self.inner {
            ActiveGameInner::Size9(g) => g.resign(core_color),
            ActiveGameInner::Size13(g) => g.resign(core_color),
            ActiveGameInner::Size19(g) => g.resign(core_color),
        }
    }

    /// Returns the active time control.
    pub fn time_control(&self) -> TimeControl {
        match &self.inner {
            ActiveGameInner::Size9(g) => g.time_control,
            ActiveGameInner::Size13(g) => g.time_control,
            ActiveGameInner::Size19(g) => g.time_control,
        }
    }

    /// Sets the time control and resets player clocks.
    pub fn set_time_control(&mut self, time_control: TimeControl) {
        match &mut self.inner {
            ActiveGameInner::Size9(g) => g.set_time_control(time_control),
            ActiveGameInner::Size13(g) => g.set_time_control(time_control),
            ActiveGameInner::Size19(g) => g.set_time_control(time_control),
        }
    }

    /// Returns references to (clock_black, clock_white).
    pub fn clocks(&self) -> (&PlayerClock, &PlayerClock) {
        match &self.inner {
            ActiveGameInner::Size9(g) => (&g.clock_black, &g.clock_white),
            ActiveGameInner::Size13(g) => (&g.clock_black, &g.clock_white),
            ActiveGameInner::Size19(g) => (&g.clock_black, &g.clock_white),
        }
    }

    /// Returns the black player clock.
    pub fn clock_black(&self) -> &PlayerClock {
        match &self.inner {
            ActiveGameInner::Size9(g) => &g.clock_black,
            ActiveGameInner::Size13(g) => &g.clock_black,
            ActiveGameInner::Size19(g) => &g.clock_black,
        }
    }

    /// Returns the white player clock.
    pub fn clock_white(&self) -> &PlayerClock {
        match &self.inner {
            ActiveGameInner::Size9(g) => &g.clock_white,
            ActiveGameInner::Size13(g) => &g.clock_white,
            ActiveGameInner::Size19(g) => &g.clock_white,
        }
    }

    /// Advances the active player's clock.
    pub fn tick_clock(&mut self, delta_seconds: f32) -> Option<(WidgetStoneColor, ClockEvent)> {
        let (color, event) = match &mut self.inner {
            ActiveGameInner::Size9(g) => g.tick_clock(delta_seconds)?,
            ActiveGameInner::Size13(g) => g.tick_clock(delta_seconds)?,
            ActiveGameInner::Size19(g) => g.tick_clock(delta_seconds)?,
        };
        let widget_color = match color {
            CoreColor::Black => WidgetStoneColor::Black,
            CoreColor::White => WidgetStoneColor::White,
        };
        Some((widget_color, event))
    }

    /// Starts or resumes the clock for the player whose turn it is.
    pub fn start_clock(&mut self) {
        let turn = self.current_turn();
        match &mut self.inner {
            ActiveGameInner::Size9(g) => match turn {
                WidgetStoneColor::Black => g.clock_black.start(),
                WidgetStoneColor::White => g.clock_white.start(),
            },
            ActiveGameInner::Size13(g) => match turn {
                WidgetStoneColor::Black => g.clock_black.start(),
                WidgetStoneColor::White => g.clock_white.start(),
            },
            ActiveGameInner::Size19(g) => match turn {
                WidgetStoneColor::Black => g.clock_black.start(),
                WidgetStoneColor::White => g.clock_white.start(),
            },
        }
    }

    /// Pauses both player clocks.
    pub fn pause_clock(&mut self) {
        match &mut self.inner {
            ActiveGameInner::Size9(g) => {
                g.clock_black.pause();
                g.clock_white.pause();
            }
            ActiveGameInner::Size13(g) => {
                g.clock_black.pause();
                g.clock_white.pause();
            }
            ActiveGameInner::Size19(g) => {
                g.clock_black.pause();
                g.clock_white.pause();
            }
        }
    }

    /// Whether either clock is running.
    pub fn is_clock_running(&self) -> bool {
        let (cb, cw) = self.clocks();
        cb.is_running || cw.is_running
    }

    /// Handles timeout for a player.
    #[allow(dead_code)]
    pub fn timeout(&mut self, player: WidgetStoneColor) {
        let core_color = match player {
            WidgetStoneColor::Black => CoreColor::Black,
            WidgetStoneColor::White => CoreColor::White,
        };
        match &mut self.inner {
            ActiveGameInner::Size9(g) => g.timeout(core_color),
            ActiveGameInner::Size13(g) => g.timeout(core_color),
            ActiveGameInner::Size19(g) => g.timeout(core_color),
        }
    }

    /// Navigates the game state to the given `NodeId` in the `GameTree`.
    pub fn navigate_to(&mut self, target: NodeId) -> bool {
        match &mut self.inner {
            ActiveGameInner::Size9(g) => g.navigate_to(target),
            ActiveGameInner::Size13(g) => g.navigate_to(target),
            ActiveGameInner::Size19(g) => g.navigate_to(target),
        }
    }

    /// Applies a setup stone (`AB` or `AW`) at the given intersection in Edit mode.
    pub fn apply_setup_stone(&mut self, point: WidgetPoint, color: WidgetStoneColor) {
        let core_pt = widget_to_core(point);
        let sgf_pt = core_pt.to_sgf();
        let core_color = match color {
            WidgetStoneColor::Black => CoreColor::Black,
            WidgetStoneColor::White => CoreColor::White,
        };
        let key = match color {
            WidgetStoneColor::Black => PropertyKey::AB,
            WidgetStoneColor::White => PropertyKey::AW,
        };
        let opp_key = match color {
            WidgetStoneColor::Black => PropertyKey::AW,
            WidgetStoneColor::White => PropertyKey::AB,
        };

        let current_node = self.tree_mut().current_mut();

        // 1. Remove from opposite setup list if present
        if let Some((_, prop)) = current_node
            .properties
            .iter_mut()
            .find(|(k, _)| *k == opp_key)
            && let PropertyValue::List(list) = prop
        {
            list.retain(|p| p != &sgf_pt);
        }

        // 2. Add to current color setup list
        let mut list = match current_node.get_property(&key) {
            Some(PropertyValue::List(l)) => l.clone(),
            Some(PropertyValue::Single(s)) => vec![s.clone()],
            _ => Vec::new(),
        };

        if !list.contains(&sgf_pt) {
            list.push(sgf_pt);
            current_node.set_property(key, PropertyValue::List(list));
        }

        // 3. Update the physical board
        match &mut self.inner {
            ActiveGameInner::Size9(g) => {
                let _ = g.board.add_stone(core_pt, core_color);
            }
            ActiveGameInner::Size13(g) => {
                let _ = g.board.add_stone(core_pt, core_color);
            }
            ActiveGameInner::Size19(g) => {
                let _ = g.board.add_stone(core_pt, core_color);
            }
        }
    }

    /// Applies a visual marker (`TR`, `CR`, `SQ`, `MA`, or `LB`) to the current node.
    pub fn apply_marker(&mut self, point: WidgetPoint, marker: WidgetMarker) {
        let sgf_pt = widget_to_core(point).to_sgf();
        let current_node = self.tree_mut().current_mut();

        match marker {
            WidgetMarker::Triangle => {
                Self::add_marker_prop(current_node, PropertyKey::TR, sgf_pt);
            }
            WidgetMarker::Circle => {
                Self::add_marker_prop(current_node, PropertyKey::CR, sgf_pt);
            }
            WidgetMarker::Square => {
                Self::add_marker_prop(current_node, PropertyKey::SQ, sgf_pt);
            }
            WidgetMarker::Cross => {
                Self::add_marker_prop(current_node, PropertyKey::MA, sgf_pt);
            }
            WidgetMarker::Text(label) => {
                let val = format!("{sgf_pt}:{label}");
                Self::add_marker_prop(current_node, PropertyKey::LB, val);
            }
            _ => {}
        }
    }

    fn add_marker_prop(node: &mut libgo_core::tree::Node, key: PropertyKey, value_str: String) {
        let mut list = match node.get_property(&key) {
            Some(PropertyValue::List(l)) => l.clone(),
            Some(PropertyValue::Single(s)) => vec![s.clone()],
            _ => Vec::new(),
        };
        if !list.contains(&value_str) {
            list.push(value_str);
            node.set_property(key, PropertyValue::List(list));
        }
    }

    /// Erases stones and markers at the specified point.
    pub fn erase_at(&mut self, point: WidgetPoint) {
        let sgf_pt = widget_to_core(point).to_sgf();
        let cur_node = self.tree_mut().current_mut();

        // Remove from AB, AW
        for key in &[PropertyKey::AB, PropertyKey::AW] {
            if let Some((_, prop)) = cur_node.properties.iter_mut().find(|(k, _)| k == key)
                && let PropertyValue::List(list) = prop
            {
                list.retain(|p| p != &sgf_pt);
            }
        }

        // Remove from markers: TR, CR, SQ, MA
        for key in &[
            PropertyKey::TR,
            PropertyKey::CR,
            PropertyKey::SQ,
            PropertyKey::MA,
        ] {
            if let Some((_, prop)) = cur_node.properties.iter_mut().find(|(k, _)| k == key)
                && let PropertyValue::List(list) = prop
            {
                list.retain(|p| p != &sgf_pt);
            }
        }

        if let Some((_, prop)) = cur_node
            .properties
            .iter_mut()
            .find(|(k, _)| *k == PropertyKey::LB)
            && let PropertyValue::List(list) = prop
        {
            list.retain(|entry| !entry.starts_with(&format!("{sgf_pt}:")));
        }

        let core_pt = widget_to_core(point);
        match &mut self.inner {
            ActiveGameInner::Size9(g) => {
                let _ = g.board.remove_stone(core_pt);
            }
            ActiveGameInner::Size13(g) => {
                let _ = g.board.remove_stone(core_pt);
            }
            ActiveGameInner::Size19(g) => {
                let _ = g.board.remove_stone(core_pt);
            }
        }
    }

    /// Returns the comment on the currently active node.
    pub fn current_comment(&self) -> String {
        self.tree()
            .current()
            .get_property_str(&PropertyKey::C)
            .unwrap_or("")
            .to_string()
    }

    /// Updates the comment on the currently active node.
    pub fn set_current_comment(&mut self, comment: String) {
        let cur_node = self.tree_mut().current_mut();
        if comment.trim().is_empty() {
            cur_node.properties.retain(|(k, _)| *k != PropertyKey::C);
        } else {
            cur_node.set_property(PropertyKey::C, PropertyValue::Single(comment));
        }
    }

    /// Exports the current position to `go_board_widget::BoardData`.
    pub fn to_board_data(&self) -> BoardData {
        let size = self.board_size();
        let mut stones = Vec::new();

        let board_ref: &dyn BoardAccess = match &self.inner {
            ActiveGameInner::Size9(g) => g,
            ActiveGameInner::Size13(g) => g,
            ActiveGameInner::Size19(g) => g,
        };

        for y in 0..size {
            for x in 0..size {
                let pt = WidgetPoint::new(x as u8, y as u8);
                let core_pt = widget_to_core(pt);
                if let Some(core_color) = board_ref.stone_color_at(core_pt) {
                    let widget_color = match core_color {
                        CoreColor::Black => WidgetStoneColor::Black,
                        CoreColor::White => WidgetStoneColor::White,
                    };
                    stones.push((pt, widget_color));
                }
            }
        }

        let last_move = self
            .tree()
            .current()
            .move_played(size)
            .and_then(|(_, mv)| mv.point())
            .map(core_to_widget);

        // Collect markers from current node
        let mut markers = Vec::new();
        let cur_node = self.tree().current();

        if let Some(prop) = cur_node.get_property(&PropertyKey::TR) {
            for s in prop.as_list() {
                if let Ok(pt) = CorePoint::from_sgf(s) {
                    markers.push((core_to_widget(pt), WidgetMarker::Triangle));
                }
            }
        }
        if let Some(prop) = cur_node.get_property(&PropertyKey::CR) {
            for s in prop.as_list() {
                if let Ok(pt) = CorePoint::from_sgf(s) {
                    markers.push((core_to_widget(pt), WidgetMarker::Circle));
                }
            }
        }
        if let Some(prop) = cur_node.get_property(&PropertyKey::SQ) {
            for s in prop.as_list() {
                if let Ok(pt) = CorePoint::from_sgf(s) {
                    markers.push((core_to_widget(pt), WidgetMarker::Square));
                }
            }
        }
        if let Some(prop) = cur_node.get_property(&PropertyKey::MA) {
            for s in prop.as_list() {
                if let Ok(pt) = CorePoint::from_sgf(s) {
                    markers.push((core_to_widget(pt), WidgetMarker::Cross));
                }
            }
        }
        if let Some(prop) = cur_node.get_property(&PropertyKey::LB) {
            for s in prop.as_list() {
                let parts: Vec<&str> = s.splitn(2, ':').collect();
                if parts.len() == 2
                    && let Ok(pt) = CorePoint::from_sgf(parts[0])
                {
                    markers.push((core_to_widget(pt), WidgetMarker::Text(parts[1].to_string())));
                }
            }
        }
        if let Some(prop) = cur_node.get_property(&PropertyKey::TB) {
            for s in prop.as_list() {
                if let Ok(pt) = CorePoint::from_sgf(s) {
                    markers.push((
                        core_to_widget(pt),
                        WidgetMarker::Territory(WidgetStoneColor::Black),
                    ));
                }
            }
        }
        if let Some(prop) = cur_node.get_property(&PropertyKey::TW) {
            for s in prop.as_list() {
                if let Ok(pt) = CorePoint::from_sgf(s) {
                    markers.push((
                        core_to_widget(pt),
                        WidgetMarker::Territory(WidgetStoneColor::White),
                    ));
                }
            }
        }

        BoardData {
            size: BoardSize::from(size as u8),
            stones,
            last_move,
            ghost_stone: None,
            heatmap: Vec::new(),
            shapes: Vec::new(),
            markers,
            show_coordinates: true,
        }
    }

    /// Returns true if the game is flagged as over (e.g. two consecutive passes or resignation).
    pub fn is_game_over(&self) -> bool {
        match &self.inner {
            ActiveGameInner::Size9(g) => g.is_game_over,
            ActiveGameInner::Size13(g) => g.is_game_over,
            ActiveGameInner::Size19(g) => g.is_game_over,
        }
    }

    /// Returns the consecutive pass count.
    pub fn consecutive_passes(&self) -> u32 {
        match &self.inner {
            ActiveGameInner::Size9(g) => g.consecutive_passes,
            ActiveGameInner::Size13(g) => g.consecutive_passes,
            ActiveGameInner::Size19(g) => g.consecutive_passes,
        }
    }

    /// Evaluates territory and calculates the score for the current board position.
    pub fn score_position(&self, dead_stones: &[WidgetPoint]) -> ScoreSummary {
        let size = self.board_size();
        let komi = self.komi();
        let rule_enum = match &self.inner {
            ActiveGameInner::Size9(g) => g.ruleset,
            ActiveGameInner::Size13(g) => g.ruleset,
            ActiveGameInner::Size19(g) => g.ruleset,
        };

        match &self.inner {
            ActiveGameInner::Size9(g) => {
                let mut dead_bb = libgo_core::bitboard::bitboard::BitBoard::EMPTY;
                for pt in dead_stones {
                    let cp = widget_to_core(*pt);
                    if cp.is_valid(9) {
                        dead_bb.set_bit(cp.to_index(9));
                    }
                }
                let res = libgo_core::rules::scoring::score_board(
                    &g.board,
                    rule_enum,
                    komi,
                    Some(dead_bb),
                );
                Self::build_score_summary(res, size, komi)
            }
            ActiveGameInner::Size13(g) => {
                let mut dead_bb = libgo_core::bitboard::bitboard::BitBoard::EMPTY;
                for pt in dead_stones {
                    let cp = widget_to_core(*pt);
                    if cp.is_valid(13) {
                        dead_bb.set_bit(cp.to_index(13));
                    }
                }
                let res = libgo_core::rules::scoring::score_board(
                    &g.board,
                    rule_enum,
                    komi,
                    Some(dead_bb),
                );
                Self::build_score_summary(res, size, komi)
            }
            ActiveGameInner::Size19(g) => {
                let mut dead_bb = libgo_core::bitboard::bitboard::BitBoard::EMPTY;
                for pt in dead_stones {
                    let cp = widget_to_core(*pt);
                    if cp.is_valid(19) {
                        dead_bb.set_bit(cp.to_index(19));
                    }
                }
                let res = libgo_core::rules::scoring::score_board(
                    &g.board,
                    rule_enum,
                    komi,
                    Some(dead_bb),
                );
                Self::build_score_summary(res, size, komi)
            }
        }
    }

    fn build_score_summary<const WORDS: usize>(
        res: libgo_core::rules::scoring::ScoreResult<WORDS>,
        size: usize,
        komi: f32,
    ) -> ScoreSummary {
        let winner = match res.winner {
            Some(CoreColor::Black) => Some(WidgetStoneColor::Black),
            Some(CoreColor::White) => Some(WidgetStoneColor::White),
            None => None,
        };
        let black_territory_points: Vec<WidgetPoint> = res
            .black_territory_points(size)
            .into_iter()
            .map(core_to_widget)
            .collect();
        let white_territory_points: Vec<WidgetPoint> = res
            .white_territory_points(size)
            .into_iter()
            .map(core_to_widget)
            .collect();
        let result_str = res.to_sgf_result();

        ScoreSummary {
            black_territory: res.black_territory,
            white_territory: res.white_territory,
            black_prisoners: res.black_prisoners,
            white_prisoners: res.white_prisoners,
            komi,
            black_total: res.black_total,
            white_total: res.white_total,
            winner,
            margin: res.margin,
            result_str,
            black_territory_points,
            white_territory_points,
        }
    }

    /// Records the game result `RE`, `TB` (Territory Black), and `TW` (Territory White) on the current SGF node and root.
    pub fn apply_score_to_sgf(&mut self, score: &ScoreSummary) {
        let root_id = self.tree().root;
        let root_node = &mut self.tree_mut().nodes[root_id.0];
        root_node.set_property(
            PropertyKey::RE,
            PropertyValue::Single(score.result_str.clone()),
        );

        let cur_id = self.tree().current;
        let cur_node = &mut self.tree_mut().nodes[cur_id.0];

        let tb_list: Vec<String> = score
            .black_territory_points
            .iter()
            .map(|p| widget_to_core(*p).to_sgf())
            .collect();
        let tw_list: Vec<String> = score
            .white_territory_points
            .iter()
            .map(|p| widget_to_core(*p).to_sgf())
            .collect();

        if !tb_list.is_empty() {
            cur_node.set_property(PropertyKey::TB, PropertyValue::List(tb_list));
        } else {
            cur_node.properties.retain(|(k, _)| *k != PropertyKey::TB);
        }

        if !tw_list.is_empty() {
            cur_node.set_property(PropertyKey::TW, PropertyValue::List(tw_list));
        } else {
            cur_node.properties.retain(|(k, _)| *k != PropertyKey::TW);
        }
    }

    /// Returns all points belonging to the connected group of stones of the same color containing `point`.
    pub fn get_connected_group(&self, point: WidgetPoint) -> Vec<WidgetPoint> {
        let size = self.board_size();
        let core_pt = widget_to_core(point);
        let board_ref: &dyn BoardAccess = match &self.inner {
            ActiveGameInner::Size9(g) => g,
            ActiveGameInner::Size13(g) => g,
            ActiveGameInner::Size19(g) => g,
        };
        let target_color = match board_ref.stone_color_at(core_pt) {
            Some(c) => c,
            None => return vec![point],
        };

        let mut group = Vec::new();
        let mut visited = vec![vec![false; size]; size];
        let mut queue = std::collections::VecDeque::new();

        queue.push_back(point);
        visited[point.y as usize][point.x as usize] = true;

        while let Some(curr) = queue.pop_front() {
            group.push(curr);
            let neighbors = [
                (curr.x.checked_sub(1), Some(curr.y)),
                (
                    if (curr.x as usize) + 1 < size {
                        Some(curr.x + 1)
                    } else {
                        None
                    },
                    Some(curr.y),
                ),
                (Some(curr.x), curr.y.checked_sub(1)),
                (
                    Some(curr.x),
                    if (curr.y as usize) + 1 < size {
                        Some(curr.y + 1)
                    } else {
                        None
                    },
                ),
            ];

            for (nx, ny) in neighbors {
                if let (Some(x), Some(y)) = (nx, ny)
                    && !visited[y as usize][x as usize]
                {
                    visited[y as usize][x as usize] = true;
                    let n_pt = WidgetPoint::new(x, y);
                    let n_core = widget_to_core(n_pt);
                    if board_ref.stone_color_at(n_core) == Some(target_color) {
                        queue.push_back(n_pt);
                    }
                }
            }
        }

        group
    }
}

/// Detailed score calculation result for presentation in GUI.
#[derive(Debug, Clone, PartialEq)]
pub struct ScoreSummary {
    pub black_territory: u32,
    pub white_territory: u32,
    pub black_prisoners: u32,
    pub white_prisoners: u32,
    pub komi: f32,
    pub black_total: f32,
    pub white_total: f32,
    pub winner: Option<WidgetStoneColor>,
    pub margin: f32,
    pub result_str: String,
    pub black_territory_points: Vec<WidgetPoint>,
    pub white_territory_points: Vec<WidgetPoint>,
}

trait BoardAccess {
    fn stone_color_at(&self, pt: CorePoint) -> Option<CoreColor>;
}

impl<const N: usize, const WORDS: usize> BoardAccess for Game<N, WORDS> {
    fn stone_color_at(&self, pt: CorePoint) -> Option<CoreColor> {
        self.board.color_at(pt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_active_game_lifecycle_19x19() {
        let mut game = ActiveGame::new(19, RuleSet::default(), 6.5);
        assert_eq!(game.board_size(), 19);
        assert_eq!(game.current_turn(), WidgetStoneColor::Black);

        // Play move at D4 (3, 15)
        let d4 = WidgetPoint::new(3, 15);
        assert!(game.play_at(d4).is_ok());
        assert_eq!(game.current_turn(), WidgetStoneColor::White);

        // Play move at Q16 (15, 3)
        let q16 = WidgetPoint::new(15, 3);
        assert!(game.play_at(q16).is_ok());
        assert_eq!(game.current_turn(), WidgetStoneColor::Black);

        let data = game.to_board_data();
        assert_eq!(data.stones.len(), 2);
        assert_eq!(data.last_move, Some(q16));

        // SGF serialization
        let sgf = game.to_sgf();
        assert!(sgf.contains("(;SZ[19]"));

        // SGF reload
        let reloaded = ActiveGame::from_sgf(&sgf).expect("Valid SGF");
        assert_eq!(reloaded.board_size(), 19);
        assert_eq!(reloaded.to_board_data().stones.len(), 2);
    }

    #[test]
    fn test_player_metadata_and_sgf() {
        let mut game = ActiveGame::new(19, RuleSet::default(), 6.5);
        game.set_player_black(PlayerInfo::new(
            "Honinbo Shusaku",
            "7d",
            PlayerController::Human,
        ));
        game.set_player_white(PlayerInfo::new(
            "KataGo Master",
            "9d",
            PlayerController::Engine(0),
        ));
        game.set_handicap(2);
        game.set_ruleset("Chinese");
        game.set_komi(7.5);

        assert_eq!(game.player_black().name, "Honinbo Shusaku");
        assert_eq!(game.player_black().rank, "7d");
        assert_eq!(game.player_white().name, "KataGo Master");
        assert_eq!(game.player_white().rank, "9d");
        assert_eq!(game.handicap(), 2);
        assert_eq!(game.ruleset_name(), "Chinese");
        assert_eq!(game.komi(), 7.5);

        let sgf = game.to_sgf();
        assert!(sgf.contains("PB[Honinbo Shusaku]"));
        assert!(sgf.contains("BR[7d]"));
        assert!(sgf.contains("PW[KataGo Master]"));
        assert!(sgf.contains("WR[9d]"));
        assert!(sgf.contains("KM[7.5]"));
        assert!(sgf.contains("HA[2]"));
        assert!(sgf.contains("RU[Chinese]"));

        let loaded = ActiveGame::from_sgf(&sgf).expect("Parse SGF with player info");
        assert_eq!(loaded.player_black().name, "Honinbo Shusaku");
        assert_eq!(loaded.player_black().rank, "7d");
        assert_eq!(loaded.player_white().name, "KataGo Master");
        assert_eq!(loaded.player_white().rank, "9d");
        assert_eq!(loaded.komi(), 7.5);
        assert_eq!(loaded.ruleset_name(), "Chinese");
    }

    #[test]
    fn test_handicap_game_white_moves_first() {
        let mut game = ActiveGame::new(19, RuleSet::default(), 0.5);
        game.set_handicap(2);
        game.apply_setup_stone(WidgetPoint::new(15, 3), WidgetStoneColor::Black);
        game.apply_setup_stone(WidgetPoint::new(3, 15), WidgetStoneColor::Black);
        let root = game.tree().root;
        game.navigate_to(root);
        assert_eq!(game.current_turn(), WidgetStoneColor::White);

        // First move is recorded as a White move, then Black answers
        game.play_at(WidgetPoint::new(3, 3)).expect("Valid move");
        assert!(game.to_sgf().contains(";W[dd]"));
        assert_eq!(game.current_turn(), WidgetStoneColor::Black);

        // Stepping back to the start keeps White to move
        game.navigate_to(root);
        assert_eq!(game.current_turn(), WidgetStoneColor::White);

        // Survives an SGF round trip
        let mut loaded = ActiveGame::from_sgf(&game.to_sgf()).expect("Valid SGF");
        let root = loaded.tree().root;
        loaded.navigate_to(root);
        assert_eq!(loaded.current_turn(), WidgetStoneColor::White);
    }

    #[test]
    fn test_active_game_different_sizes() {
        let mut game9 = ActiveGame::new(9, RuleSet::default(), 7.0);
        assert_eq!(game9.board_size(), 9);

        let game13 = ActiveGame::new(13, RuleSet::default(), 6.5);
        assert_eq!(game13.board_size(), 13);

        game9.resize_board(19);
        assert_eq!(game9.board_size(), 19);
    }

    #[test]
    fn test_edit_mode_setup_and_markers() {
        let mut game = ActiveGame::new(19, RuleSet::default(), 6.5);
        let p1 = WidgetPoint::new(3, 3);
        let p2 = WidgetPoint::new(15, 15);

        game.apply_setup_stone(p1, WidgetStoneColor::Black);
        game.apply_setup_stone(p2, WidgetStoneColor::White);
        game.apply_marker(p1, WidgetMarker::Triangle);
        game.apply_marker(p2, WidgetMarker::Text("A".to_string()));

        let data = game.to_board_data();
        assert!(data.stone_at(p1) == Some(WidgetStoneColor::Black));
        assert!(data.stone_at(p2) == Some(WidgetStoneColor::White));
        assert_eq!(data.markers.len(), 2);

        // Erase p1
        game.erase_at(p1);
        let data_after_erase = game.to_board_data();
        assert!(data_after_erase.stone_at(p1).is_none());
    }

    #[test]
    fn test_comments_sync() {
        let mut game = ActiveGame::new(19, RuleSet::default(), 6.5);
        assert_eq!(game.current_comment(), "");

        game.set_current_comment("This is a test comment.".to_string());
        assert_eq!(game.current_comment(), "This is a test comment.");

        let sgf = game.to_sgf();
        assert!(sgf.contains("This is a test comment."));
    }

    #[test]
    fn test_scoring_and_territory_sgf_persistence() {
        let mut game = ActiveGame::new(9, RuleSet::default(), 5.5);
        // Setup stones to create territories
        game.apply_setup_stone(WidgetPoint::new(0, 0), WidgetStoneColor::Black);
        game.apply_setup_stone(WidgetPoint::new(1, 0), WidgetStoneColor::Black);
        game.apply_setup_stone(WidgetPoint::new(0, 1), WidgetStoneColor::Black);

        let score = game.score_position(&[]);
        assert!(score.black_total >= 0.0);

        game.apply_score_to_sgf(&score);
        let sgf = game.to_sgf();
        assert!(sgf.contains("RE["));

        let loaded = ActiveGame::from_sgf(&sgf).expect("Valid SGF with score");
        let board_data = loaded.to_board_data();
        let has_territory = board_data
            .markers
            .iter()
            .any(|(_, m)| matches!(m, WidgetMarker::Territory(_)));
        assert!(has_territory || score.black_territory_points.is_empty());
    }

    #[test]
    fn test_live_evaluation_math() {
        let game = ActiveGame::new(9, RuleSet::default(), 6.5);
        let score = game.score_position(&[]);
        let raw_diff = (score.black_territory + score.black_prisoners) as f32
            - (score.white_territory + score.white_prisoners) as f32;
        let net_lead = score.black_total - score.white_total;

        // With equal empty board: raw_diff = 0.0, net_lead = -6.5 (White leads by Komi)
        assert_eq!(raw_diff, 0.0);
        assert!((net_lead - (-6.5)).abs() < 0.01);

        // Winrate estimation: logistic curve around net_lead = -6.5 should favor White (< 0.5 for Black)
        let est_winrate = 1.0 / (1.0 + (-0.15 * net_lead).exp());
        assert!(est_winrate < 0.5);
        assert!(est_winrate > 0.0);
    }

    #[test]
    fn test_evaluation_recording_and_chart_data() {
        let mut game = ActiveGame::new(9, RuleSet::default(), 6.5);

        // Play move 1: Black
        game.play_at(WidgetPoint::new(2, 2)).unwrap();
        {
            let node = game.tree_mut().current_mut();
            node.set_property(
                PropertyKey::Winrate,
                PropertyValue::Single("55.4".to_string()),
            );
            node.set_property(
                PropertyKey::ScoreLead,
                PropertyValue::Single("+1.5".to_string()),
            );
            node.set_property(
                PropertyKey::Custom("AI_ENGINE".to_string()),
                PropertyValue::Single("KataGo".to_string()),
            );
        }

        // Play move 2: White
        game.play_at(WidgetPoint::new(6, 6)).unwrap();
        {
            let node = game.tree_mut().current_mut();
            node.set_property(
                PropertyKey::Winrate,
                PropertyValue::Single("52.0".to_string()),
            );
            node.set_property(
                PropertyKey::ScoreLead,
                PropertyValue::Single("+0.8".to_string()),
            );
            node.set_property(
                PropertyKey::Custom("AI_ENGINE".to_string()),
                PropertyValue::Single("KataGo".to_string()),
            );
        }

        // Check SGF roundtrip
        let sgf = game.to_sgf();
        assert!(sgf.contains("WR_AI[55.4]"));
        assert!(sgf.contains("SB[+1.5]"));
        assert!(sgf.contains("AI_ENGINE[KataGo]"));

        let loaded = ActiveGame::from_sgf(&sgf).expect("Valid SGF");
        let chart_data = go_chart_widget::ChartData::from_game_tree(loaded.tree());
        assert_eq!(chart_data.len(), 3); // Root + 2 moves

        let p1 = chart_data.find_by_move(1).expect("Move 1");
        assert!((p1.winrate - 0.554).abs() < 0.01);
        assert!((p1.score_lead - 1.5).abs() < 0.01);

        let p2 = chart_data.find_by_move(2).expect("Move 2");
        assert!((p2.winrate - 0.520).abs() < 0.01);
        assert!((p2.score_lead - 0.8).abs() < 0.01);
    }

    #[test]
    fn test_active_game_time_controls_and_clocks() {
        let tc = TimeControl::Fischer {
            main_time: 300,
            increment: 5,
        };
        let mut game = ActiveGame::with_time_control(19, RuleSet::default(), 6.5, tc);
        assert_eq!(game.time_control(), tc);
        assert_eq!(game.clock_black().formatted_time(), "05:00");
        assert_eq!(game.clock_white().formatted_time(), "05:00");

        game.start_clock();
        assert!(game.is_clock_running());

        // Black plays move at (3, 3)
        game.play_at(WidgetPoint::new(3, 3)).unwrap();
        assert!(!game.clock_black().is_running);
        assert!(game.clock_white().is_running);
        assert_eq!(game.clock_black().main_time_left, 305.0); // 300 + 5 increment

        // SGF contains TM, OT, BL
        let sgf = game.to_sgf();
        assert!(sgf.contains("TM[300]"));
        assert!(sgf.contains("OT[5 sec increment]"));
        assert!(sgf.contains("BL[300.0]"));
    }

    #[test]
    fn test_active_game_clock_ticking_and_timeout() {
        let tc = TimeControl::SuddenDeath { main_time: 10 };
        let mut game = ActiveGame::with_time_control(9, RuleSet::default(), 6.5, tc);
        game.start_clock();

        let event = game.tick_clock(12.0);
        assert_eq!(event, Some((WidgetStoneColor::Black, ClockEvent::Timeout)));
        assert!(game.is_game_over());
        assert_eq!(
            game.tree().root().get_property_str(&PropertyKey::RE),
            Some("W+T")
        );
    }

    #[test]
    fn test_edit_mode_time_control_sgf_sync() {
        use crate::views::edit::EditState;

        let mut game = ActiveGame::new(19, RuleSet::default(), 6.5);
        let mut edit_state = EditState::default();

        // 1. Initially game has no time control
        edit_state.sync_with_game(&game);
        assert_eq!(edit_state.time_control_mode, "none");

        // 2. User changes to Japanese Byo-Yomi (25 min + 5x30s) in EDIT mode
        edit_state.time_control_mode = "japanese".to_string();
        edit_state.main_time_minutes = 25;
        edit_state.byoyomi_periods = 5;
        edit_state.byoyomi_period_seconds = 30;

        let tc = edit_state.to_time_control();
        game.set_time_control(tc);

        // 3. Verify ActiveGame updated
        assert_eq!(
            game.time_control(),
            TimeControl::Japanese {
                main_time: 1500,
                periods: 5,
                period_time: 30,
            }
        );
        assert_eq!(game.clock_black().formatted_time(), "25:00");

        // 4. Verify SGF serialization has TM and OT
        let sgf = game.to_sgf();
        assert!(sgf.contains("TM[1500]"));
        assert!(sgf.contains("OT[5x30 byo-yomi]"));

        // 5. Load SGF from string into a fresh ActiveGame
        let loaded = ActiveGame::from_sgf(&sgf).expect("Valid SGF");
        assert_eq!(
            loaded.time_control(),
            TimeControl::Japanese {
                main_time: 1500,
                periods: 5,
                period_time: 30,
            }
        );

        // 6. Sync another EditState with loaded game
        let mut loaded_edit_state = EditState::default();
        loaded_edit_state.sync_with_game(&loaded);
        assert_eq!(loaded_edit_state.time_control_mode, "japanese");
        assert_eq!(loaded_edit_state.main_time_minutes, 25);
        assert_eq!(loaded_edit_state.byoyomi_periods, 5);
        assert_eq!(loaded_edit_state.byoyomi_period_seconds, 30);
    }
}
