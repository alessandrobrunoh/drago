use drago_macros::buff;

/// Frozen in a block of ice: nothing gets in and nothing comes out.
#[buff(
    key = "ice_bound",
    name = "Nel ghiaccio",
    duration = 4.0,
    untouchable = true,
    cleansable = false
)]
pub struct IceBound {}
