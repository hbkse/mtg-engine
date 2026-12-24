use crate::helpers::*;
use crate::ids::ABBOT_OF_KERAL_KEEP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Abbot of Keral Keep: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// When this creature enters, exile the top card of your library. Until end of turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABBOT_OF_KERAL_KEEP,
        "Abbot of Keral Keep",
        "{1}{R}",
        &["Human", "Monk"],
        2,
        1,
    )
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("When this creature enters, exile the top card of your library. Until end of turn, you may play that card."),
    )
}
