use super::*;

#[test]
fn pen_and_undo_update_content_state() {
    let mut board = InkBoard::new();
    assert!(!board.has_content());

    board.begin_stroke(InkTool::Pen, INK_COLORS[0], 10.0, 10.0, 0);
    board.move_stroke(40.0, 40.0, 16);
    board.end_stroke();
    assert!(board.has_content());

    let mut frame = vec![0u8; 64 * 64 * 4];
    board.composite_onto_bgra(&mut frame, 64, 64, 16);
    let painted = frame.chunks_exact(4).any(|px| px[2] > 100);
    assert!(
        painted,
        "pen stroke should composite red channel onto frame"
    );

    assert!(board.undo());
    assert!(!board.has_content());
    assert!(!board.undo());
}

#[test]
fn laser_fades_and_prunes_after_ttl() {
    let mut board = InkBoard::new();
    board.begin_stroke(InkTool::Laser, INK_COLORS[0], 5.0, 5.0, 100);
    board.move_stroke(30.0, 20.0, 150);
    board.end_stroke();
    assert!(board.has_laser());

    assert!(board.render_layer(64, 64, 400).is_some());
    board.prune_laser(2000);
    assert!(!board.has_laser());
    assert!(!board.has_content());
}

#[test]
fn capture_input_sets_minimum_alpha_on_empty_pixels() {
    let board = InkBoard::new();
    let pass_through = board.render_overlay_bgra(8, 8, 0, false);
    assert!(pass_through.chunks_exact(4).all(|px| px[3] == 0));

    let clickable = board.render_overlay_bgra(8, 8, 0, true);
    assert!(clickable.chunks_exact(4).all(|px| px[3] == 1));
}
