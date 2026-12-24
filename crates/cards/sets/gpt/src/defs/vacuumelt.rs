use crate::ids::VACUUMELT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Vacuumelt: Replicate {2}{U} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)
// Return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VACUUMELT, "Vacuumelt", "{2}{U}")
        .with_ability(Ability::replicate("{2}{U}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
