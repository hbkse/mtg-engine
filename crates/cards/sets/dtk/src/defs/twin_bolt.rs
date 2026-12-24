use crate::ids::TWIN_BOLT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Twin Bolt: Twin Bolt deals 2 damage divided as you choose among one or two targets.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TWIN_BOLT, "Twin Bolt", "{1}{R}").spell(
        vec![TargetSpec::any_target().divided_among_at_most(2, 2)],
        // Rule 601.2d: each target's share is how many times it is listed.
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}
