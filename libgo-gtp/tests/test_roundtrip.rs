use libgo_gtp::{parse_vertex, Color, ParseError, Vertex};

#[test]
fn test_j_rule_comprehensive() {
    // 19x19 board columns: A, B, C, D, E, F, G, H, J, K, L, M, N, O, P, Q, R, S, T
    let cols = [
        ('A', 0),
        ('B', 1),
        ('C', 2),
        ('D', 3),
        ('E', 4),
        ('F', 5),
        ('G', 6),
        ('H', 7),
        ('J', 8),
        ('K', 9),
        ('L', 10),
        ('M', 11),
        ('N', 12),
        ('O', 13),
        ('P', 14),
        ('Q', 15),
        ('R', 16),
        ('S', 17),
        ('T', 18),
    ];

    for (col, expected_x) in cols {
        let x = Vertex::col_to_x(col).unwrap();
        assert_eq!(x, expected_x, "Column {col} should map to X index {expected_x}");
        let back_col = Vertex::x_to_col(x).unwrap();
        assert_eq!(back_col, col);
    }

    // Check that 'I' fails in all cases
    assert_eq!(Vertex::col_to_x('I'), Err(ParseError::InvalidColumn('I')));
    assert_eq!(Vertex::col_to_x('i'), Err(ParseError::InvalidColumn('I')));
    assert!(parse_vertex("I10").is_err());
    assert!(parse_vertex("i4").is_err());
    assert!(Vertex::point('I', 10).is_err());
}

#[test]
fn test_2d_coords_conversion_19x19() {
    // Top-left: A19 -> (0, 0)
    let a19 = Vertex::Point('A', 19);
    assert_eq!(a19.to_2d_coords(19).unwrap(), (0, 0));
    assert_eq!(Vertex::from_2d_coords(0, 0, 19).unwrap(), a19);

    // Bottom-left: A1 -> (0, 18)
    let a1 = Vertex::Point('A', 1);
    assert_eq!(a1.to_2d_coords(19).unwrap(), (0, 18));
    assert_eq!(Vertex::from_2d_coords(0, 18, 19).unwrap(), a1);

    // Top-right: T19 -> (18, 0)
    let t19 = Vertex::Point('T', 19);
    assert_eq!(t19.to_2d_coords(19).unwrap(), (18, 0));
    assert_eq!(Vertex::from_2d_coords(18, 0, 19).unwrap(), t19);

    // Center (Tengen): K10 on 19x19 -> (9, 9)
    let k10 = Vertex::Point('K', 10);
    assert_eq!(k10.to_2d_coords(19).unwrap(), (9, 9));
    assert_eq!(Vertex::from_2d_coords(9, 9, 19).unwrap(), k10);

    // Star point Q16 -> (15, 3)
    let q16 = Vertex::Point('Q', 16);
    assert_eq!(q16.to_2d_coords(19).unwrap(), (15, 3));
    assert_eq!(Vertex::from_2d_coords(15, 3, 19).unwrap(), q16);
}

#[test]
fn test_vertex_bounds_checking() {
    let t19 = Vertex::Point('T', 19);
    // T19 is valid on 19x19, but out of bounds on 9x9 or 13x13
    assert!(t19.to_2d_coords(19).is_ok());
    assert!(t19.to_2d_coords(9).is_err());
    assert!(t19.to_2d_coords(13).is_err());

    let j9 = Vertex::Point('J', 9); // J is x=8, valid on 9x9
    assert_eq!(j9.to_2d_coords(9).unwrap(), (8, 0));

    let k9 = Vertex::Point('K', 9); // K is x=9, out of bounds on 9x9 (0..8)
    assert!(k9.to_2d_coords(9).is_err());
}

#[test]
fn test_color_utilities() {
    assert_eq!(Color::Black.opponent(), Color::White);
    assert_eq!(Color::White.opponent(), Color::Black);
    assert_eq!(!Color::Black, Color::White);
    assert_eq!(!Color::White, Color::Black);
    assert_eq!(Color::Black.to_char(), 'B');
    assert_eq!(Color::White.to_char(), 'W');
    assert_eq!(Color::from_char('b').unwrap(), Color::Black);
    assert_eq!(Color::from_char('W').unwrap(), Color::White);
    assert!(Color::from_char('z').is_err());
}
