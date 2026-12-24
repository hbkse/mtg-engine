use crate::helpers::*;
use crate::ids::GUNDABAD_OPPORTUNIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Gundabad Opportunist: When this creature enters, exile the top card of your library. Until the end of your next turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUNDABAD_OPPORTUNIST,
        "Gundabad Opportunist",
        "{3}{R}",
        &["Goblin", "Rogue"],
        4,
        2,
    )
    .with_ability(
        Ability::when_enters(may_play_top(1, None, PlayUntil::EndOfYourNextTurn))
            .with_text("When this creature enters, exile the top card of your library. Until the end of your next turn, you may play that card."),
    )
}
