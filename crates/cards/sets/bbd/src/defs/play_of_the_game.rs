use crate::helpers::*;
use crate::ids::PLAY_OF_THE_GAME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Play of the Game: Assist (Another player can pay up to {6} of this spell's cost.)
// Exile all nonland permanents.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PLAY_OF_THE_GAME, "Play of the Game", "{6}{W}{W}")
        .with_ability(Ability::assist())
        .spell(
            vec![],
            Effect::exile(Objects::Matching(nonland_permanent())),
        )
}
