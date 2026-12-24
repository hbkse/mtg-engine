use crate::ids::FLAMES_OF_THE_FIREBRAND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Flames of the Firebrand: Flames of the Firebrand deals 3 damage divided as you choose among one, two, or three targets.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLAMES_OF_THE_FIREBRAND, "Flames of the Firebrand", "{2}{R}").spell(
        // Rule 601.2d: the division is announced with the targets.
        vec![TargetSpec::any_target().divided_among_at_most(3, 3)],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}
