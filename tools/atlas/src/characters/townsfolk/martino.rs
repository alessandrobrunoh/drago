use crate::{
    Point,
    characters::{Pose, bearded_head, layer, legs, rolled_sleeve, stall, turned, work_clothes},
    paint::Canvas,
    palette::*,
};

/// Repairs: a broad man in a leather apron, with a hammer and an anvil.
pub(in crate::characters) fn martino(c: &mut Canvas, p: &Pose) {
    rolled_sleeve(c, p, 1, BONE);
    legs(c, p, NIGHT[1], 2, LEATHER);
    work_clothes(c, p, 7, BONE, LEATHER);
    bearded_head(c, p, DARK_BARK, LEATHER);
    let hand = p.hands[0];
    layer(c, |c| {
        let at = turned(hand, -100 + p.wind);
        let mut panel = |points: &[Point], color| {
            c.poly(
                &points.iter().map(|&(u, v)| at(u, v)).collect::<Vec<_>>(),
                color,
            );
        };
        panel(&[(-4, -1), (9, -1), (9, 1), (-4, 1)], BARK[1]);
        panel(&[(8, -4), (13, -4), (13, 4), (8, 4)], STEEL[0]);
        panel(&[(9, -4), (13, -4), (13, 3), (10, 3)], STEEL[1]);
    });
    layer(c, |c| rolled_sleeve(c, p, 0, BONE));
    stall(
        c,
        [BRONZE, BONE],
        &[
            "......................",
            "..333333333333....5...",
            "1222222222222....555..",
            "..1122222211......4...",
            ".....2222.........4...",
            "...11111111.......4...",
        ],
        &[INK, STEEL[0], STEEL[1], STEEL[2], BARK[1], STEEL[1]],
    );
    c.outline(INK);
}
