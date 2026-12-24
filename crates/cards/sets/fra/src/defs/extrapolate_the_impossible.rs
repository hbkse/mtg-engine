use crate::ids::EXTRAPOLATE_THE_IMPOSSIBLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Extrapolate the Impossible: You may reveal exactly two cards you own with different names from outside the game. An opponent chooses one of them. You put that card into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        EXTRAPOLATE_THE_IMPOSSIBLE,
        "Extrapolate the Impossible",
        "{1}{B}",
    )
    .spell(
        vec![],
        Effect::RevealFromOutsideGame {
            count: 2,
            chooser: PlayerRef::EachOpponent,
        },
    )
}
