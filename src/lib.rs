use mod_api::Hooks;

#[derive(Default)]
struct FpsBoost;

// Horizon frustum-culls the world before mod hooks; an extra entity cap hid visible mobs.
#[mod_api::horizon_mod]
impl Hooks for FpsBoost {}
