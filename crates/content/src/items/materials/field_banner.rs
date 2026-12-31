use drago_macros::material;

/// Carried in the bag to raise an aura and to claim a territory. Only the test
/// commands give it, so nobody sells it. It is a material because that is what
/// stacks in the bag without being drunk or worn.
#[material(
    key = "field_banner",
    name = "Stendardo da campo",
    weight = 3.0,
    tradable = false
)]
pub struct FieldBanner {}
