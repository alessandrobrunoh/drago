use drago_macros::buff;

/// Inside the chrysalis. It lasts a little more than one of its beats, and is as
/// strong as the rules allow.
#[buff(key = "enclosed", name = "Crisalide", duration = 0.7, taken = -0.75)]
pub struct Enclosed {}
