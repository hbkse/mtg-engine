use crate::ids::HORSES_OF_THE_BRUINEN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Horses of the Bruinen: Return up to two target creatures to their owners' hands. Scry 1. The Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HORSES_OF_THE_BRUINEN, "Horses of the Bruinen", "{3}{U}{U}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::EachTarget),
            Effect::scry(1),
            Effect::ring_tempts_you(),
        ]),
    )
}
