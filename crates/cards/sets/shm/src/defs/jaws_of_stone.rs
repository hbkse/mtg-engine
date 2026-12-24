use crate::ids::JAWS_OF_STONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jaws of Stone: Jaws of Stone deals X damage divided as you choose among any number of targets, where X is the number of Mountains you control as you cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JAWS_OF_STONE, "Jaws of Stone", "{5}{R}").spell(
        // Rule 601.2d: X is counted as the targets are chosen; with no
        // Mountains there's nothing to divide and no target (115.6).
        vec![TargetSpec::any_target().divided_amount(Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::permanent().subtype("Mountain").you_control()),
            what: Aggregate::Count,
        })],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}
