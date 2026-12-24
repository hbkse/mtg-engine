use crate::ids::FORKED_LIGHTNING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Forked Lightning: Forked Lightning deals 4 damage divided as you choose among one, two, or three target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FORKED_LIGHTNING, "Forked Lightning", "{3}{R}").spell(
        // Rule 601.2d: the division is announced with the targets.
        vec![TargetSpec::creature().divided_among_at_most(4, 3)],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}
