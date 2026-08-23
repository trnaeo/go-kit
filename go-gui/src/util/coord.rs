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
}
