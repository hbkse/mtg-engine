use crate::ids::INTO_THE_VOID;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Into the Void: Return up to two target creatures to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INTO_THE_VOID, "Into the Void", "{3}{U}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
