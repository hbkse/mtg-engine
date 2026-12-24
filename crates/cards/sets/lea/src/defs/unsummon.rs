use crate::ids::UNSUMMON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Unsummon: Return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNSUMMON, "Unsummon", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
