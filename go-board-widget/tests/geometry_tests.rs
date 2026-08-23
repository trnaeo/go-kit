use go_board_widget::geom::{BoardGeometry, STAR_POINTS_13, STAR_POINTS_19, STAR_POINTS_9};
use go_board_widget::markers::{HeatmapPoint, Marker};
use go_board_widget::state::{BoardCache, BoardData};
use go_board_widget::theme::BoardTheme;
use go_board_widget::types::{BoardSize, Point, StoneColor};
use iced::{Point as PixelPoint, Rectangle, Size};

#[test]
fn test_point_sgf_conversion() {
    let p = Point::new(15, 3);
    assert_eq!(p.to_sgf(), "pd");
    assert_eq!(Point::from_sgf("pd"), Some(p));

    let corner_top_left = Point::new(0, 0);
    assert_eq!(corner_top_left.to_sgf(), "aa");
    assert_eq!(Point::from_sgf("aa"), Some(corner_top_left));

    let corner_bot_right = Point::new(18, 18);
    assert_eq!(corner_bot_right.to_sgf(), "ss");
    assert_eq!(Point::from_sgf("ss"), Some(corner_bot_right));

    // Invalid SGF
    assert_eq!(Point::from_sgf(""), None);
    assert_eq!(Point::from_sgf("a"), None);
    assert_eq!(Point::from_sgf("abc"), None);
}

#[test]
fn test_point_gtp_conversion() {
    // 19x19 Board:
    // Q16 = col 15 ('Q'), row 3 (19 - 16 = 3)
    let q16 = Point::new(15, 3);
    assert_eq!(q16.to_gtp(19), "Q16");
    assert_eq!(Point::from_gtp("Q16", 19), Some(q16));

    // A1 = col 0 ('A'), row 18 (19 - 1 = 18)
    let a1 = Point::new(0, 18);
    assert_eq!(a1.to_gtp(19), "A1");
    assert_eq!(Point::from_gtp("A1", 19), Some(a1));

    // T19 = col 18 ('T'), row 0 (19 - 19 = 0)
    let t19 = Point::new(18, 0);
    assert_eq!(t19.to_gtp(19), "T19");
    assert_eq!(Point::from_gtp("T19", 19), Some(t19));

    // Check 'I' is skipped in GTP: H is 7, J is 8
    let h10 = Point::new(7, 9);
    assert_eq!(h10.to_gtp(19), "H10");
    assert_eq!(Point::from_gtp("H10", 19), Some(h10));

    let j10 = Point::new(8, 9);
    assert_eq!(j10.to_gtp(19), "J10");
    assert_eq!(Point::from_gtp("J10", 19), Some(j10));

    // Invalid GTP coordinates
    assert_eq!(Point::from_gtp("I10", 19), None); // 'I' is invalid
    assert_eq!(Point::from_gtp("A0", 19), None);  // 0 is out of bounds
    assert_eq!(Point::from_gtp("A20", 19), None); // > 19 out of bounds
    assert_eq!(Point::from_gtp("Z10", 19), None); // > 19 out of bounds
}

#[test]
fn test_index_conversion() {
    let p = Point::new(3, 4);
    let idx = p.to_index(19);
    assert_eq!(idx, 4 * 19 + 3);
    assert_eq!(Point::from_index(idx, 19), Some(p));

    assert_eq!(Point::from_index(361, 19), None);
}

#[test]
fn test_board_geometry_conversions() {
    let bounds = Rectangle::new(PixelPoint::new(0.0, 0.0), Size::new(800.0, 800.0));
    let geom = BoardGeometry::new(bounds, 19, true);

    assert_eq!(geom.board_size, 19);
    assert!(geom.cell_size > 0.0);
    assert!(geom.stone_radius > 0.0);

    // Test point to pixel and pixel to point roundtrip for every point on 19x19
    for y in 0..19 {
        for x in 0..19 {
            let pt = Point::new(x, y);
            let pixel = geom.point_to_pixel(pt);
            let mapped_pt = geom.pixel_to_point(pixel, geom.default_hitbox_tolerance());
            assert_eq!(mapped_pt, Some(pt), "Mismatch for point ({x}, {y})");
        }
    }

    // Test clicking slightly off-center within tolerance
    let center_p = Point::new(9, 9);
    let center_pixel = geom.point_to_pixel(center_p);
    let offset_pixel = PixelPoint::new(
        center_pixel.x + geom.cell_size * 0.2,
        center_pixel.y - geom.cell_size * 0.2,
    );
    assert_eq!(
        geom.pixel_to_point(offset_pixel, geom.default_hitbox_tolerance()),
        Some(center_p)
    );

    // Test clicking far away (outside tolerance)
    let outside_pixel = PixelPoint::new(
        center_pixel.x + geom.cell_size * 0.49,
        center_pixel.y + geom.cell_size * 0.49,
    );
    assert_eq!(
        geom.pixel_to_point(outside_pixel, geom.cell_size * 0.3),
        None
    );

    // Test clicking far outside the board bounds
    let far_away = PixelPoint::new(-100.0, -100.0);
    assert_eq!(
        geom.pixel_to_point(far_away, geom.default_hitbox_tolerance()),
        None
    );
}

#[test]
fn test_star_points_definitions() {
    assert_eq!(STAR_POINTS_19.len(), 9);
    assert!(STAR_POINTS_19.contains(&(3, 3)));
    assert!(STAR_POINTS_19.contains(&(9, 9)));
    assert!(STAR_POINTS_19.contains(&(15, 15)));

    assert_eq!(STAR_POINTS_13.len(), 5);
    assert!(STAR_POINTS_13.contains(&(3, 3)));
    assert!(STAR_POINTS_13.contains(&(6, 6)));
    assert!(STAR_POINTS_13.contains(&(9, 9)));

    assert_eq!(STAR_POINTS_9.len(), 5);
    assert!(STAR_POINTS_9.contains(&(2, 2)));
    assert!(STAR_POINTS_9.contains(&(4, 4)));
    assert!(STAR_POINTS_9.contains(&(6, 6)));
}

#[test]
fn test_board_data_builder() {
    let data = BoardData::new(BoardSize::Nineteen)
        .with_stones([(Point::new(3, 3), StoneColor::Black), (Point::new(15, 3), StoneColor::White)])
        .with_last_move(Some(Point::new(15, 3)))
        .with_markers([(Point::new(9, 9), Marker::Triangle)])
        .with_heatmap([(Point::new(3, 4), HeatmapPoint::new(0.55, 1200, 0.85))])
        .with_ghost(Some((Point::new(4, 4), StoneColor::Black)))
        .with_coordinates(true);

    assert_eq!(data.size.size(), 19);
    assert_eq!(data.stone_at(Point::new(3, 3)), Some(StoneColor::Black));
    assert_eq!(data.stone_at(Point::new(15, 3)), Some(StoneColor::White));
    assert_eq!(data.stone_at(Point::new(0, 0)), None);
    assert_eq!(data.last_move, Some(Point::new(15, 3)));
    assert_eq!(data.marker_at(Point::new(9, 9)), Some(&Marker::Triangle));
    assert_eq!(data.ghost_stone, Some((Point::new(4, 4), StoneColor::Black)));
}

#[test]
fn test_stone_color_toggle() {
    assert_eq!(!StoneColor::Black, StoneColor::White);
    assert_eq!(!StoneColor::White, StoneColor::Black);
    assert_eq!(StoneColor::Black.opponent(), StoneColor::White);
    assert_eq!(StoneColor::Black.to_char(), 'B');
    assert_eq!(StoneColor::White.to_char(), 'W');
}

#[test]
fn test_theme_contrast_colors() {
    let theme = BoardTheme::kaya();
    assert_eq!(theme.marker_color_for(Some(StoneColor::Black)), theme.marker_on_black);
    assert_eq!(theme.marker_color_for(Some(StoneColor::White)), theme.marker_on_white);
    assert_eq!(theme.marker_color_for(None), theme.marker_on_empty);

    let _shin_kaya = BoardTheme::shin_kaya();
    let _dark_slate = BoardTheme::dark_slate();
    let _flat_light = BoardTheme::flat_light();
}

#[test]
fn test_board_cache_invalidation() {
    let mut cache = BoardCache::new();
    cache.invalidate_stones();
    cache.invalidate_grid();
    cache.clear();
}

#[cfg(feature = "libgo-core")]
#[test]
fn test_libgo_core_interoperability() {
    let core_point = libgo_core::coord::Point::new(5, 7);
    let widget_point: Point = core_point.into();
    assert_eq!(widget_point, Point::new(5, 7));

    let back_to_core: libgo_core::coord::Point = widget_point.into();
    assert_eq!(back_to_core, core_point);

    let core_color = libgo_core::color::Color::Black;
    let widget_color: StoneColor = core_color.into();
    assert_eq!(widget_color, StoneColor::Black);

    let back_to_core_color: libgo_core::color::Color = widget_color.into();
    assert_eq!(back_to_core_color, core_color);
}
