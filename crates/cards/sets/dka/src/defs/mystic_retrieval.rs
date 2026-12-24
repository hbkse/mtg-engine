use crate::helpers::*;
use crate::ids::MYSTIC_RETRIEVAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mystic Retrieval: Return target instant or sorcery card from your graveyard to your hand.
// Flashback {2}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MYSTIC_RETRIEVAL, "Mystic Retrieval", "{3}{U}")
        .with_ability(Ability::flashback("{2}{R}"))
        .spell(
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
