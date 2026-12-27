use crate::items::weapons::ash_book::AshBook;
use drago_macros::item;

#[item(
    key = "ash_book_2",
    tier = 2,
    like = AshBook,
    attack = bolts(29.0, 0.9, 7.0, Dark),
    damage = 0.08
)]
pub struct AshBook2 {}
