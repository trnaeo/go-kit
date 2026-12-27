use std::path::PathBuf;

use go_board_widget::{BoardEvent, Point, StoneColor};
use libgo_core::tree::NodeId;
use libgo_engine::GtpResponse;

use crate::config::{StoneStyleChoice, ThemeChoice};
use crate::engine::EngineSlot;
use crate::game::PlayerController;

/// Active top-level application mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppMode {
    #[default]
    Play,
    Edit,
    Config,
}

/// Active tab in the Play mode right sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlayTab {
    #[default]
    MoveHistory,
    EngineConsole,
}

/// Tools available in the Edit mode toolbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EditTool {
    #[default]
    PlayStone,
    SetupBlack,
    SetupWhite,
    Triangle,
    Circle,
    Square,
    Cross,
    LetterLabel,
    NumberLabel,
    Eraser,
}

/// Tabs in the Edit mode right panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EditRightTab {
    #[default]
    GameTree,
    GameInfo,
    EngineConsole,
}

/// Categories in the Config mode split-view navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConfigCategory {
    #[default]
    Engines,
    Appearance,
    RulesTime,
    System,
}

/// Top-level application message enum.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Message {
    // --- Mode Navigation ---
    SelectMode(AppMode),

    // --- Board Widget Events ---
    Board(BoardEvent),

    // --- Game Actions ---
    PlayAt(Point),
    Pass,
    Resign,
    NewGame,
    OpenSgfPrompt,
    SgfFileOpened(Option<PathBuf>),
    SaveSgfPrompt,
    SgfSavePathChosen(Option<PathBuf>),
    NavigateTo(NodeId),
    JumpToStart,
    JumpToEnd,
    StepForward,
    StepBackward,

    // --- Engine Controls & Subscriptions ---
    ToggleEngine,
    StartEngine(usize),
    StopEngine,
    ToggleContinuousAnalysis,
    EngineResponse(EngineSlot, GtpResponse),
    EngineDisconnected(EngineSlot),
    GtpInputChanged(String),
    SendGtpInput,
    ClearGtpLogs,
    SelectConsoleTargetSlot(Option<EngineSlot>),
    ToggleCandidateMoves,
    TogglePvPreview,
    ToggleOwnershipHeatmap,
    TestEngine(usize),
    EngineTestFinished(usize, Result<String, String>),
    StartBatchAnalysis(u64),
    CancelBatchAnalysis,

    // --- Autonomous Bot & Match Controls ---
    ToggleBotMatch,
    TriggerBotMove(StoneColor),
    /// Color to move and the bot-move epoch at the time the move was queued.
    BotMoveDelayPassed(StoneColor, u64),

    // --- Play Mode UI ---
    SetPlayTab(PlayTab),

    // --- Edit Mode UI (Tree, Annotations, Game Rules & Players SGF Info) ---
    SetEditRightTab(EditRightTab),
    SetEditTool(EditTool),
    CommentChanged(String),
    ApplyComment,
    SelectTreeNode(NodeId),
    PvMoveHovered(Option<Point>),
    EditBoardSize(u8),
    EditKomi(f32),
    EditHandicap(u32),
    EditRuleset(String),
    EditPlayerName(StoneColor, String),
    EditPlayerRank(StoneColor, String),
    EditPlayerController(StoneColor, PlayerController),
    ApplyGameInfo,

    // --- Config Mode UI (Engines, Appearance, System Preferences) ---
    SelectConfigCategory(ConfigCategory),
    AddEngineProfile,
    EditEngineName(usize, String),
    EditEngineExecutable(usize, String),
    EditEngineArgs(usize, String),
    EditEngineTimeout(usize, u64),
    BrowseEnginePath(usize),
    EnginePathChosen(usize, Option<PathBuf>),
    DeleteEngineProfile(usize),
    SetActiveEngine(usize),
    UpdateTheme(ThemeChoice),
    UpdateStoneStyle(StoneStyleChoice),
    UpdateHeatmapOpacity(f32),
    UpdateBotMoveDelay(u64),
    ToggleCoordinates,
    ToggleShowScoreEstimation,
    ToggleShowWinrateGauge,
    ToggleRecordAnalysisInPlay,
    ToggleRecordInternalScore,
    ToggleDebugGtpLogging,
    SaveSettings,

    // --- Chart & Evaluation Graph Actions (EDIT Mode) ---
    ChartEvent(go_chart_widget::ChartEvent),
    SetChartMode(go_chart_widget::ChartMode),
    ToggleShowChart,

    // --- Scoring & Territory Actions ---
    ToggleTerritoryDisplay,
    EstimateScore,
    ToggleDeadStone(Point),
    AcceptGameScore,
    ResumeGameFromScore,
    TriggerManualScoring,

    // --- Clock & Time Management ---
    ClockTick(std::time::Instant),
    ToggleClockPause,
    ResetClocks,
    EditTimeControlMode(String),
    EditMainTimeMinutes(u32),
    EditFischerIncrement(u32),
    EditByoyomiPeriods(u32),
    EditByoyomiPeriodSeconds(u32),
    EditCanadianStones(u32),
    EditCanadianPeriodSeconds(u32),

    // --- Toast / Status Notifications ---
    DismissToast,
}
