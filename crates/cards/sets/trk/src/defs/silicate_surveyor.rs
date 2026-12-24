use crate::helpers::*;
use crate::ids::SILICATE_SURVEYOR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Silicate Surveyor: Reach
// When this creature enters, exile the top card of your library. Until the end of your next turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILICATE_SURVEYOR,
        "Silicate Surveyor",
        "{4}{R}",
        &["Tholian", "Scout"],
        4,
        4,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
        )
        .with_text("When this creature enters, exile the top card of your library. Until the end of your next turn, you may play that card."),
    )
}
