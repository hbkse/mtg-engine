use crate::ids::UNDO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Undo: Return two target creatures to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNDO, "Undo", "{1}{U}{U}").spell(
        vec![TargetSpec::creature().exactly(Amount::Fixed(2))],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
