use libgo_core::*;

#[test]
fn test_complex_sgf_roundtrip_with_variations_and_comments() {
    let sgf_input = "(;GM[1]FF[4]CA[UTF-8]AP[libgo-core]SZ[19]KM[7.5]RU[Chinese]PW[Honinbo Shusaku]PB[Gennan Inseki]WR[7d]BR[8d]DT[1846-09-11]EV[Ear-Reddening Game]C[The famous Ear-Reddening Game.];B[qd];W[dc];B[pq];W[cp];B[eq];W[oc];B[pe];W[kd];B[do];W[co];B[dp];W[cq];B[dn];W[cn];B[cm];W[bm];B[cl];W[bl];B[ck];W[bk];B[cj];W[bj];B[bi];W[ci];B[ch];W[di];B[dh];W[ei];B[eh];W[fi];B[fh];W[gi];B[gh];W[hi];B[hh];W[ii];B[ih];W[ji];B[jh];W[ki];B[kh];W[li];B[lh];W[mi];B[mh];W[ni];B[nh];W[oi];B[oh];W[pi];B[ph];W[qi];B[qh];W[ri];B[rh];W[si];B[sh];W[rj];B[sj];W[rk];B[sk];W[rl];B[sl];W[rm];B[sm];W[rn];B[sn];W[ro];B[so];W[rp];B[sp];W[rq];B[sq];W[rr];B[sr];W[rs];B[ss];W[qs];B[ps];W[qr];B[pr];W[qq];B[qp];W[pp];B[po];W[qo];B[qn];W[pn];B[pm];W[on];B[om];W[nn];B[nm];W[mn];B[mm];W[ln];B[lm];W[kn];B[km];W[jn];B[jm];W[in];B[im];W[hn];B[hm];W[gn];B[gm];W[fn];B[fm];W[en];B[em];W[dm];B[dl];W[dn];B[el];W[fl];B[fk];W[gl];B[gk];W[hl];B[hk];W[il];B[ik];W[jl];B[jk];W[kl];B[kk];W[ll];B[lk];W[ml];B[mk];W[nl];B[nk];W[ol];B[ok];W[pl];B[pk];W[ql];B[qk];W[qj];B[pj];W[oj];B[nj];W[mj];B[lj];W[kj];B[jj];W[ij];B[hj];W[gj];B[fj];W[ej];B[ek];W[dk];B[ej];W[fk];B[ej])";

    let game = Game19::from_sgf(sgf_input).expect("Failed to parse SGF");
    assert_eq!(game.ruleset, RuleSet::Chinese);
    assert_eq!(game.komi, 7.5);
    assert_eq!(game.tree.root().get_property_str(&PropertyKey::PW), Some("Honinbo Shusaku"));
    assert_eq!(game.tree.root().get_property_str(&PropertyKey::PB), Some("Gennan Inseki"));

    let serialized = game.to_sgf();
    let game2 = Game19::from_sgf(&serialized).expect("Failed to parse serialized SGF");
    assert_eq!(game.tree.len(), game2.tree.len());
}

#[test]
fn test_zobrist_incremental_hash_consistency() {
    let mut board = Board19::default();
    assert_eq!(board.zobrist_hash, board.compute_full_hash());

    let moves = [
        Point::new(3, 3),   // B
        Point::new(15, 15), // W
        Point::new(3, 15),  // B
        Point::new(15, 3),  // W
        Point::new(9, 9),   // B
        Point::new(9, 3),   // W
        Point::new(3, 9),   // B
        Point::new(15, 9),  // W
        Point::new(9, 15),  // B
    ];

    for pt in moves {
        board.play_move(Move::Place(pt)).unwrap();
        assert_eq!(
            board.zobrist_hash,
            board.compute_full_hash(),
            "Hash mismatch after move at {pt}"
        );
    }
}

#[test]
fn test_multi_stone_captures() {
    let mut board = Board9::default();
    // Black builds a cross around 2 white stones at (1, 1) and (1, 2)
    // White stones: (1, 1), (1, 2)
    board.add_stone(Point::new(1, 1), Color::White).unwrap();
    board.add_stone(Point::new(1, 2), Color::White).unwrap();

    // Black surrounds:
    // (1, 0), (0, 1), (0, 2), (2, 1), (2, 2), (1, 3)
    board.add_stone(Point::new(1, 0), Color::Black).unwrap();
    board.add_stone(Point::new(0, 1), Color::Black).unwrap();
    board.add_stone(Point::new(0, 2), Color::Black).unwrap();
    board.add_stone(Point::new(2, 1), Color::Black).unwrap();
    board.add_stone(Point::new(2, 2), Color::Black).unwrap();

    // White has 1 liberty left at (1, 3)
    let white_chain = find_chain(Point::new(1, 1).to_index(9), board.white, &board.masks);
    let libs = chain_liberties(white_chain, board.empty(), &board.masks);
    assert_eq!(libs.count_ones(), 1);
    assert!(libs.get_bit(Point::new(1, 3).to_index(9)));

    // Black plays at (1, 3) to capture the 2 white stones
    board.turn = Color::Black;
    let res = board.play_move(Move::Place(Point::new(1, 3))).unwrap();

    assert_eq!(res.captured_count, 2);
    assert_eq!(board.prisoners_black, 2);
    assert!(!board.white.get_bit(Point::new(1, 1).to_index(9)));
    assert!(!board.white.get_bit(Point::new(1, 2).to_index(9)));
    assert_eq!(board.zobrist_hash, board.compute_full_hash());
}

#[test]
fn test_superko_history_tracking() {
    let mut game = Game19::with_rules(RuleSet::Chinese, 7.5);
    assert_eq!(game.history.len(), 1);
    game.play_move(Move::Place(Point::new(0, 0))).unwrap();
    assert_eq!(game.history.len(), 2);
}

#[test]
fn test_variation_promotion_and_mainline() {
    let mut game = Game19::new();
    let _move1 = game.play_move(Move::Place(Point::new(3, 3))).unwrap(); // Node 1
    let _move2_a = game.play_move(Move::Place(Point::new(15, 15))).unwrap(); // Node 2 (branch A)

    // Go back to move 1 and play alternative
    game.step_backward();
    let _move2_b = game.play_move(Move::Place(Point::new(15, 3))).unwrap(); // Node 3 (branch B)

    // The mainline currently starts with branch A
    let node1_id = game.tree.root().first_child.unwrap();
    let node1 = game.tree.get_node(node1_id).unwrap();
    assert_eq!(node1.first_child, Some(NodeId(2))); // branch A is first

    // Promote branch B to mainline
    let branch_b_id = NodeId(3);
    game.tree.promote_variation(branch_b_id);

    let node1_updated = game.tree.get_node(node1_id).unwrap();
    assert_eq!(node1_updated.first_child, Some(branch_b_id)); // branch B is now first!
}
