use std::fmt;
use crate::color::{Color, Move};

/// Strong type for referencing a Node inside the GameTree arena.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(pub usize);

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.0)
    }
}

/// SGF and Analysis property keys.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PropertyKey {
    // Moves
    B,
    W,
    // Setup
    AB,
    AW,
    AE,
    // Node annotations
    C,
    N,
    // Game info
    SZ,
    KM,
    HA,
    RU,
    PB,
    PW,
    BR,
    WR,
    RE,
    DT,
    EV,
    GN,
    GC,
    FF,
    GM,
    AP,
    SO,
    US,
    CP,
    // Time
    TM,
    OT,
    BL,
    WL,
    OB,
    OW,
    // Markup
    CR,
    SQ,
    TR,
    MA,
    LB,
    // Territory
    TB,
    TW,
    // AI Analysis / Custom
    Winrate,
    ScoreLead,
    Visits,
    PV,
    Custom(String),
}

impl PropertyKey {
    pub fn as_str(&self) -> &str {
        match self {
            Self::B => "B",
            Self::W => "W",
            Self::AB => "AB",
            Self::AW => "AW",
            Self::AE => "AE",
            Self::C => "C",
            Self::N => "N",
            Self::SZ => "SZ",
            Self::KM => "KM",
            Self::HA => "HA",
            Self::RU => "RU",
            Self::PB => "PB",
            Self::PW => "PW",
            Self::BR => "BR",
            Self::WR => "WR",
            Self::RE => "RE",
            Self::DT => "DT",
            Self::EV => "EV",
            Self::GN => "GN",
            Self::GC => "GC",
            Self::FF => "FF",
            Self::GM => "GM",
            Self::AP => "AP",
            Self::SO => "SO",
            Self::US => "US",
            Self::CP => "CP",
            Self::TM => "TM",
            Self::OT => "OT",
            Self::BL => "BL",
            Self::WL => "WL",
            Self::OB => "OB",
            Self::OW => "OW",
            Self::CR => "CR",
            Self::SQ => "SQ",
            Self::TR => "TR",
            Self::MA => "MA",
            Self::LB => "LB",
            Self::TB => "TB",
            Self::TW => "TW",
            Self::Winrate => "WR_AI",
            Self::ScoreLead => "SB",
            Self::Visits => "VN",
            Self::PV => "PV",
            Self::Custom(s) => s.as_str(),
        }
    }

    pub fn from_str_key(s: &str) -> Self {
        match s.trim() {
            "B" => Self::B,
            "W" => Self::W,
            "AB" => Self::AB,
            "AW" => Self::AW,
            "AE" => Self::AE,
            "C" => Self::C,
            "N" => Self::N,
            "SZ" => Self::SZ,
            "KM" => Self::KM,
            "HA" => Self::HA,
            "RU" => Self::RU,
            "PB" => Self::PB,
            "PW" => Self::PW,
            "BR" => Self::BR,
            "WR" => Self::WR,
            "RE" => Self::RE,
            "DT" => Self::DT,
            "EV" => Self::EV,
            "GN" => Self::GN,
            "GC" => Self::GC,
            "FF" => Self::FF,
            "GM" => Self::GM,
            "AP" => Self::AP,
            "SO" => Self::SO,
            "US" => Self::US,
            "CP" => Self::CP,
            "TM" => Self::TM,
            "OT" => Self::OT,
            "BL" => Self::BL,
            "WL" => Self::WL,
            "OB" => Self::OB,
            "OW" => Self::OW,
            "CR" => Self::CR,
            "SQ" => Self::SQ,
            "TR" => Self::TR,
            "MA" => Self::MA,
            "LB" => Self::LB,
            "TB" => Self::TB,
            "TW" => Self::TW,
            "WR_AI" | "AI_WR" => Self::Winrate,
            "SB" => Self::ScoreLead,
            "VN" => Self::Visits,
            "PV" => Self::PV,
            other => Self::Custom(other.to_string()),
        }
    }
}

impl fmt::Display for PropertyKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// A node's property value in SGF: either a single string or a list of values (e.g. AB[dd][pd]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PropertyValue {
    Single(String),
    List(Vec<String>),
}

impl PropertyValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Single(s) => Some(s.as_str()),
            Self::List(list) => list.first().map(|s| s.as_str()),
        }
    }

    pub fn as_list(&self) -> Vec<&str> {
        match self {
            Self::Single(s) => vec![s.as_str()],
            Self::List(list) => list.iter().map(|s| s.as_str()).collect(),
        }
    }
}

/// A single node in the Arena GameTree.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: NodeId,
    pub parent: Option<NodeId>,
    pub first_child: Option<NodeId>,
    pub next_sibling: Option<NodeId>,
    pub prev_sibling: Option<NodeId>,
    pub properties: Vec<(PropertyKey, PropertyValue)>,
}

impl Node {
    pub fn new(id: NodeId, parent: Option<NodeId>) -> Self {
        Self {
            id,
            parent,
            first_child: None,
            next_sibling: None,
            prev_sibling: None,
            properties: Vec::new(),
        }
    }

    pub fn get_property(&self, key: &PropertyKey) -> Option<&PropertyValue> {
        self.properties.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub fn get_property_str(&self, key: &PropertyKey) -> Option<&str> {
        self.get_property(key).and_then(|v| v.as_str())
    }

    pub fn set_property(&mut self, key: PropertyKey, value: PropertyValue) {
        if let Some(existing) = self.properties.iter_mut().find(|(k, _)| *k == key) {
            existing.1 = value;
        } else {
            self.properties.push((key, value));
        }
    }

    pub fn add_property_value(&mut self, key: PropertyKey, value: String) {
        if let Some(existing) = self.properties.iter_mut().find(|(k, _)| *k == key) {
            match &mut existing.1 {
                PropertyValue::Single(first) => {
                    let prev = std::mem::take(first);
                    existing.1 = PropertyValue::List(vec![prev, value]);
                }
                PropertyValue::List(list) => {
                    list.push(value);
                }
            }
        } else {
            self.properties.push((key, PropertyValue::Single(value)));
        }
    }

    pub fn move_played(&self, board_size: usize) -> Option<(Color, Move)> {
        if let Some(b_val) = self.get_property_str(&PropertyKey::B) {
            let mv = Move::from_sgf(b_val, board_size).ok()?;
            Some((Color::Black, mv))
        } else if let Some(w_val) = self.get_property_str(&PropertyKey::W) {
            let mv = Move::from_sgf(w_val, board_size).ok()?;
            Some((Color::White, mv))
        } else {
            None
        }
    }

    pub fn comment(&self) -> Option<&str> {
        self.get_property_str(&PropertyKey::C)
    }
}
