#[cfg(feature = "interop")]
mod interop_tests {
    use libgo_core::{color::Color as CoreColor, color::Move as CoreMove, coord::Point as CorePoint};
    use libgo_gtp::{Color, Vertex};

    #[test]
    fn test_interop_color_conversions() {
        let black = Color::Black;
        let core_black: CoreColor = black.into();
        assert_eq!(core_black, CoreColor::Black);

        let white = Color::White;
        let core_white: CoreColor = white.into();
        assert_eq!(core_white, CoreColor::White);

        let from_core_b: Color = CoreColor::Black.into();
        assert_eq!(from_core_b, Color::Black);
    }

    #[test]
    fn test_interop_vertex_point_conversions() {
        let v = Vertex::Point('D', 4);
        let pt = v.to_core_point(19).unwrap();
        // D is 3rd col (0-based: A=0, B=1, C=2, D=3)
        // row 4 on 19x19 is 19 - 4 = 15 (0-based from top)
        assert_eq!(pt, CorePoint::new(3, 15));

        let back_v = Vertex::from_core_point(pt, 19).unwrap();
        assert_eq!(back_v, v);
    }

    #[test]
    fn test_interop_move_conversions() {
        let pass = Vertex::Pass;
        let core_pass = pass.to_core_move(19).unwrap();
        assert_eq!(core_pass, CoreMove::Pass);
        assert_eq!(Vertex::from_core_move(core_pass, 19).unwrap(), pass);

        let resign = Vertex::Resign;
        let core_resign = resign.to_core_move(19).unwrap();
        assert_eq!(core_resign, CoreMove::Resign);
        assert_eq!(Vertex::from_core_move(core_resign, 19).unwrap(), resign);

        let play_d4 = Vertex::Point('D', 4);
        let core_play = play_d4.to_core_move(19).unwrap();
        assert_eq!(core_play, CoreMove::Place(CorePoint::new(3, 15)));
        assert_eq!(Vertex::from_core_move(core_play, 19).unwrap(), play_d4);
    }
}
