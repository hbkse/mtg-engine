use crate::helpers::*;
use crate::ids::GRUESOME_FATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Gruesome Fate: Each opponent loses 1 life for each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRUESOME_FATE, "Gruesome Fate", "{2}{B}").spell(
        vec![],
        Effect::LoseLife {
            player: PlayerRef::EachOpponent,
            amount: count(creatures_you_control()),
        },
    )
}
