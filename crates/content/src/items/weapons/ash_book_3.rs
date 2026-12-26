use crate::items::weapons::ash_book::AshBook;
use drago_macros::item;

#[item(
    key = "ash_book_3",
    tier = 3,
    like = AshBook,
    attack = bolts(36.0, 0.9, 7.0, Dark),
    damage = 0.17
)]
pub struct AshBook3 {}
