use crate::helpers::*;
use crate::ids::CACKLING_FIEND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Cackling Fiend: When this creature enters, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CACKLING_FIEND,
        "Cackling Fiend",
        "{2}{B}{B}",
        &["Zombie"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            discard_for(1, PlayerRef::EachOpponent),
        )
        .with_text("When this creature enters, each opponent discards a card."),
    )
}
