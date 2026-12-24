use crate::ids::SILENT_DEPARTURE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Silent Departure: Return target creature to its owner's hand.
// Flashback {4}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SILENT_DEPARTURE, "Silent Departure", "{U}")
        .with_ability(Ability::flashback("{4}{U}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
