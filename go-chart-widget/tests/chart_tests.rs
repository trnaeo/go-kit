use go_chart_widget::{
    ChartCache, ChartData, ChartDataPoint, ChartEvent, ChartGeometry, ChartMode, ChartTheme,
    ChartWidget, MistakeSeverity,
};
use iced::{Point, Rectangle, Size};

#[test]
fn test_chart_data_creation_and_sorting() {
    let p3 = ChartDataPoint::new(3, 0.65, 3.2);
    let p1 = ChartDataPoint::new(1, 0.52, 0.5);
    let p2 = ChartDataPoint::new(2, 0.48, -0.2);

    let data = ChartData::new(vec![p3, p1, p2]);

    assert_eq!(data.len(), 3);
    assert_eq!(data.get(0).unwrap().move_number, 1);
    assert_eq!(data.get(1).unwrap().move_number, 2);
    assert_eq!(data.get(2).unwrap().move_number, 3);
    assert_eq!(data.max_move_number(), 3);
}

#[test]
fn test_min_max_score_span() {
    let data = ChartData::new(vec![
        ChartDataPoint::new(0, 0.50, 0.0),
        ChartDataPoint::new(1, 0.55, 2.0),
        ChartDataPoint::new(2, 0.40, -3.5),
    ]);

    let (min_s, max_s) = data.min_max_score();
    // Default minimal clamp span is at least [-5.0, 5.0]
    assert!(min_s <= -5.0);
    assert!(max_s >= 5.0);

    let big_data = ChartData::new(vec![
        ChartDataPoint::new(1, 0.99, 35.0),
        ChartDataPoint::new(2, 0.05, -28.0),
    ]);

    let (b_min, b_max) = big_data.min_max_score();
    assert_eq!(b_min, -28.0);
    assert_eq!(b_max, 35.0);
}

#[test]
fn test_mistake_detection_black_and_white() {
    let points = vec![
        // Move 0: root
        ChartDataPoint::new(0, 0.50, 0.0),
        // Move 1: Black plays, drops winrate from 0.50 to 0.25 (loss = 0.25 -> Blunder)
        ChartDataPoint::new(1, 0.25, -6.0),
        // Move 2: White plays, Black winrate increases to 0.40 (White loss = 0.15 -> Mistake)
        ChartDataPoint::new(2, 0.40, -2.0),
        // Move 3: Black plays, winrate drops to 0.33 (loss = 0.07 -> Inaccuracy)
        ChartDataPoint::new(3, 0.33, -3.5),
        // Move 4: White plays, winrate changes to 0.35 (White loss = 0.02 -> Normal move)
        ChartDataPoint::new(4, 0.35, -3.0),
    ];

    let data = ChartData::new(points);
    let mistakes = data.detect_mistakes(0.05, 0.10, 0.20);

    assert_eq!(mistakes.len(), 3);

    // Move 1: Blunder
    assert_eq!(mistakes[0].move_number, 1);
    assert_eq!(mistakes[0].severity, MistakeSeverity::Blunder);
    assert!((mistakes[0].winrate_loss - 0.25).abs() < 0.001);

    // Move 2: Mistake
    assert_eq!(mistakes[1].move_number, 2);
    assert_eq!(mistakes[1].severity, MistakeSeverity::Mistake);
    assert!((mistakes[1].winrate_loss - 0.15).abs() < 0.001);

    // Move 3: Inaccuracy
    assert_eq!(mistakes[2].move_number, 3);
    assert_eq!(mistakes[2].severity, MistakeSeverity::Inaccuracy);
    assert!((mistakes[2].winrate_loss - 0.07).abs() < 0.001);
}

#[test]
fn test_geometry_coordinates_and_transforms() {
    let bounds = Rectangle::new(Point::new(0.0, 0.0), Size::new(400.0, 200.0));
    let geom = ChartGeometry::new(bounds, 100, (-10.0, 10.0), ChartMode::Winrate, true);

    // Baseline should be vertically in the middle of plot_rect
    let baseline = geom.baseline_pixel_y();
    assert_eq!(baseline, geom.plot_rect.y + geom.plot_rect.height * 0.5);

    // Winrate: 1.0 -> top, 0.0 -> bottom, 0.5 -> baseline
    assert_eq!(geom.winrate_to_pixel_y(1.0), geom.plot_rect.y);
    assert_eq!(geom.winrate_to_pixel_y(0.0), geom.plot_rect.y + geom.plot_rect.height);
    assert_eq!(geom.winrate_to_pixel_y(0.5), baseline);

    // Step conversion
    let step_0_x = geom.step_to_pixel_x(0);
    assert_eq!(step_0_x, geom.plot_rect.x);

    let step_100_x = geom.step_to_pixel_x(100);
    assert_eq!(step_100_x, geom.plot_rect.x + geom.plot_rect.width);

    // Hit-testing pixel to step
    assert_eq!(geom.pixel_x_to_step(step_0_x, 5.0), Some(0));
    assert_eq!(geom.pixel_x_to_step(step_100_x, 5.0), Some(100));
    assert_eq!(geom.pixel_x_to_step((step_0_x + step_100_x) / 2.0, 5.0), Some(50));
    assert_eq!(geom.pixel_x_to_step(-50.0, 5.0), None);
}

#[test]
fn test_geometry_score_mode_centering() {
    let bounds = Rectangle::new(Point::new(0.0, 0.0), Size::new(400.0, 200.0));
    let geom = ChartGeometry::new(bounds, 50, (-12.0, 8.0), ChartMode::ScoreLead, true);

    let baseline = geom.baseline_pixel_y();
    // 0.0 score must align with baseline
    assert_eq!(geom.score_to_pixel_y(0.0), baseline);

    // +score_max should be at top
    assert_eq!(geom.score_to_pixel_y(geom.score_max), geom.plot_rect.y);
    // -score_max should be at bottom
    assert_eq!(geom.score_to_pixel_y(-geom.score_max), geom.plot_rect.y + geom.plot_rect.height);
}

#[test]
fn test_theme_presets_and_widget_builder() {
    let dark_theme = ChartTheme::dark();
    let light_theme = ChartTheme::light();
    let slate_theme = ChartTheme::slate();

    assert_ne!(dark_theme.background, light_theme.background);
    assert_eq!(slate_theme.mistake_color(MistakeSeverity::Blunder), slate_theme.blunder_color);

    let data = ChartData::empty();
    let cache = ChartCache::new();

    let _widget = ChartWidget::<ChartEvent>::new(&data)
        .current_move(5)
        .mode(ChartMode::ScoreLead)
        .theme(dark_theme)
        .cache(&cache)
        .show_labels(true)
        .inaccuracy_threshold(0.05)
        .mistake_threshold(0.10)
        .blunder_threshold(0.20)
        .on_event(|e| e);
}

#[cfg(feature = "libgo-core")]
#[test]
fn test_from_game_tree() {
    use libgo_core::tree::{GameTree, PropertyKey, PropertyValue};

    let mut tree = GameTree::new();
    let root = tree.root;

    // Add child move 1
    let child1 = tree.add_child(root);
    if let Some(node) = tree.get_node_mut(child1) {
        node.set_property(PropertyKey::B, PropertyValue::Single("pd".to_string()));
        node.set_property(PropertyKey::Winrate, PropertyValue::Single("0.542".to_string()));
        node.set_property(PropertyKey::ScoreLead, PropertyValue::Single("0.8".to_string()));
    }

    // Add child move 2
    let child2 = tree.add_child(child1);
    if let Some(node) = tree.get_node_mut(child2) {
        node.set_property(PropertyKey::W, PropertyValue::Single("dp".to_string()));
        node.set_property(PropertyKey::Winrate, PropertyValue::Single("52.0".to_string())); // 52%
        node.set_property(PropertyKey::ScoreLead, PropertyValue::Single("0.3".to_string()));
    }

    let chart_data = ChartData::from_game_tree(&tree);
    assert_eq!(chart_data.len(), 3); // root + 2 moves
    assert_eq!(chart_data.get(0).unwrap().move_number, 0);
    assert_eq!(chart_data.get(1).unwrap().move_number, 1);
    assert!((chart_data.get(1).unwrap().winrate - 0.542).abs() < 0.001);
    assert_eq!(chart_data.get(2).unwrap().move_number, 2);
    assert!((chart_data.get(2).unwrap().winrate - 0.52).abs() < 0.001);
}
