use crate::helpers::*;
use crate::ids::SIZZLING_CHANGELING;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Sizzling Changeling: Changeling (This card is every creature type.)
// When this creature dies, exile the top card of your library. Until the end of your next turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIZZLING_CHANGELING,
        "Sizzling Changeling",
        "{2}{R}",
        &["Shapeshifter"],
        3,
        2,
    )
    .with_keywords(&[Changeling])
    .with_ability(
        Ability::when_dies(may_play_top(1, None, PlayUntil::EndOfYourNextTurn)).with_text(
            "When this creature dies, exile the top card of your library. Until the end of your next turn, you may play that card.",
        ),
    )
}
