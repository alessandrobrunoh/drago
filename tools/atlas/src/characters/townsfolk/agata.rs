use crate::{
    characters::{Pose, layer, legs, rolled_sleeve, stall, tied_hair, work_clothes},
    paint::Canvas,
    palette::*,
};

/// Sells runes: a woman in violet, with the three of them on her counter.
pub(in crate::characters) fn agata(c: &mut Canvas, p: &Pose) {
    rolled_sleeve(c, p, 1, DAMASK);
    legs(c, p, NIGHT[1], 2, LEATHER);
    work_clothes(c, p, 5, DAMASK, BONE);
    tied_hair(c, p, DARK_BARK, VIOLET);
    layer(c, |c| rolled_sleeve(c, p, 0, DAMASK));
    stall(
        c,
        [VIOLET, BONE],
        &[
            "..1.........444.......",
            ".121.......45554..66..",
            "12221..333.45554.6776.",
            ".121...343..444..6776.",
            "..1....333........66..",
        ],
        &[
            INK, FIRE[1], FIRE[2], BARK[1], GOLD[1], GOLD[2], STEEL[0], STEEL[1],
        ],
    );
    c.outline(INK);
}
