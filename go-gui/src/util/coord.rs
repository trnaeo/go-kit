use go_board_widget::Point as WidgetPoint;
use libgo_core::coord::Point as CorePoint;
use libgo_gtp::Vertex as GtpVertex;

/// Converts a board coordinate from `go_board_widget::Point` (u8) to `libgo_core::Point` (u8).
#[inline]
pub fn widget_to_core(p: WidgetPoint) -> CorePoint {
    CorePoint::new(p.x, p.y)
}

/// Converts a board coordinate from `libgo_core::Point` (u8) to `go_board_widget::Point` (u8).
#[inline]
pub fn core_to_widget(p: CorePoint) -> WidgetPoint {
    WidgetPoint::new(p.x, p.y)
}

/// Converts a `libgo_gtp::Vertex` to `go_board_widget::Point` given the board size.
pub fn gtp_to_widget(vertex: &GtpVertex, board_size: usize) -> Option<WidgetPoint> {
    match vertex {
        GtpVertex::Pass | GtpVertex::Resign => None,
        GtpVertex::Point(col_char, row_num) => {
            let col = match col_char.to_ascii_uppercase() {
                c @ 'A'..='H' => (c as u8 - b'A') as usize,
                c @ 'J'..='T' => (c as u8 - b'A' - 1) as usize,
                _ => return None,
            };
            let row_val = *row_num as usize;
            if row_val < 1 || row_val > board_size || col >= board_size {
                return None;
            }
            let row = (board_size - row_val) as u8;
            Some(WidgetPoint::new(col as u8, row))
        }
    }
}

/// Converts a `go_board_widget::Point` to `libgo_gtp::Vertex` given the board size.
pub fn widget_to_gtp(point: WidgetPoint, board_size: usize) -> Option<GtpVertex> {
    if (point.x as usize) >= board_size || (point.y as usize) >= board_size {
        return None;
    }
    let col_char = if point.x < 8 {
        (b'A' + point.x) as char
    } else {
        (b'A' + point.x + 1) as char
    };
    let row_num = (board_size - (point.y as usize)) as u8;
    Some(GtpVertex::Point(col_char, row_num))
}

/// Converts a whitespace-separated GTP vertex list (e.g. the reply to `final_status_list`)
/// to board points, skipping anything that is not a point on the board.
pub fn gtp_vertex_list_to_widget(list: &str, board_size: usize) -> Vec<WidgetPoint> {
    let mut points = Vec::new();
    for token in list.split_whitespace() {
        if let Ok(("", vertex)) = libgo_gtp::parse_vertex(token)
            && let Some(point) = gtp_to_widget(&vertex, board_size)
            && !points.contains(&point)
        {
            points.push(point);
        }
    }
    points
}

/// Formats a coordinate point as standard GTP notation string (e.g. "D4", "Q16").
pub fn format_gtp_coord(point: WidgetPoint, board_size: usize) -> String {
    if let Some(vertex) = widget_to_gtp(point, board_size) {
        vertex.to_string()
    } else {
        format!("({},{})", point.x, point.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_coord_conversions() {
        let wp = WidgetPoint::new(3, 15); // D4 on 19x19 (row 15 = 19 - 4)
        let core_p = widget_to_core(wp);
        assert_eq!(core_p, CorePoint::new(3, 15));
        assert_eq!(core_to_widget(core_p), wp);

        let gtp = widget_to_gtp(wp, 19).unwrap();
        assert_eq!(gtp, GtpVertex::Point('D', 4));

        let back_wp = gtp_to_widget(&gtp, 19).unwrap();
        assert_eq!(back_wp, wp);

        // Test Tengen (9, 9) on 19x19 -> K10
        let tengen = WidgetPoint::new(9, 9);
        let gtp_tengen = widget_to_gtp(tengen, 19).unwrap();
        assert_eq!(gtp_tengen, GtpVertex::Point('K', 10));
        assert_eq!(gtp_to_widget(&gtp_tengen, 19).unwrap(), tengen);
    }

    #[test]
    fn test_gtp_vertex_list_conversion() {
        // B6 on 9x9: second column, row 6 from the bottom
        assert_eq!(
            gtp_vertex_list_to_widget("B6", 9),
            vec![WidgetPoint::new(1, 3)]
        );
        assert_eq!(
            gtp_vertex_list_to_widget(" E9 F9  G9\nF8 E9 ", 9),
            vec![
                WidgetPoint::new(4, 0),
                WidgetPoint::new(5, 0),
                WidgetPoint::new(6, 0),
                WidgetPoint::new(5, 1),
            ]
        );
        // Empty replies, passes, points off the board and other text yield nothing
        assert!(gtp_vertex_list_to_widget("", 9).is_empty());
        assert!(gtp_vertex_list_to_widget("pass K10 KataGo B6x", 9).is_empty());
    }
}
