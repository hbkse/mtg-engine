use crate::ids::CHANDRAS_PYROHELIX;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chandra's Pyrohelix: Chandra's Pyrohelix deals 2 damage divided as you choose among one or two targets.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHANDRAS_PYROHELIX, "Chandra's Pyrohelix", "{1}{R}").spell(
        vec![TargetSpec::any_target().divided_among_at_most(2, 2)],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}
