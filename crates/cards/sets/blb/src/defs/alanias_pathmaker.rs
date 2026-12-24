use crate::helpers::*;
use crate::ids::ALANIAS_PATHMAKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Alania's Pathmaker: When this creature enters, exile the top card of your library. Until the end of your next turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALANIAS_PATHMAKER,
        "Alania's Pathmaker",
        "{3}{R}",
        &["Otter", "Wizard"],
        4,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
        )
        .with_text("When this creature enters, exile the top card of your library. Until the end of your next turn, you may play that card."),
    )
}
