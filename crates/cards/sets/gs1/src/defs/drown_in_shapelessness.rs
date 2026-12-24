use crate::ids::DROWN_IN_SHAPELESSNESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Drown in Shapelessness: Return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DROWN_IN_SHAPELESSNESS, "Drown in Shapelessness", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
