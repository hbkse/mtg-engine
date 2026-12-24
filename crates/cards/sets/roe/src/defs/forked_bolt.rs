use crate::ids::FORKED_BOLT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Forked Bolt: Forked Bolt deals 2 damage divided as you choose among one or two targets.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FORKED_BOLT, "Forked Bolt", "{R}").spell(
        // Rule 601.2d: the division is announced with the targets.
        vec![TargetSpec::any_target().divided_among_at_most(2, 2)],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}
