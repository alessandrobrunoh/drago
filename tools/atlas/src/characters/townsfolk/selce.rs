use crate::{
    characters::{Pose, bearded_head, layer, legs, rolled_sleeve, stall, work_clothes},
    paint::Canvas,
    palette::*,
};

/// Changes runes: an old man with a beard as grey as flint, with a stone to
/// break the old rune on and its pieces.
pub(in crate::characters) fn selce(c: &mut Canvas, p: &Pose) {
    rolled_sleeve(c, p, 1, NIGHT);
    legs(c, p, NIGHT[0], 2, LEATHER);
    work_clothes(c, p, 7, NIGHT, TEAL);
    bearded_head(c, p, STEEL, TEAL);
    layer(c, |c| rolled_sleeve(c, p, 0, NIGHT));
    stall(
        c,
        [TEAL, NIGHT],
        &[
            "......................",
            "...1111111............",
            "..122222221.....4.....",
            ".12223322221...454..4.",
            ".11111111111..4.4..45.",
        ],
        &[INK, STEEL[0], STEEL[1], STEEL[2], VIOLET[1], VIOLET[2]],
    );
    c.outline(INK);
}
