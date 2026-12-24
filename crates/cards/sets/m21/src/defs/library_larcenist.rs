use crate::ids::LIBRARY_LARCENIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Library Larcenist: Whenever this creature attacks, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIBRARY_LARCENIST,
        "Library Larcenist",
        "{2}{U}",
        &["Merfolk", "Rogue"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(Trigger::this_attacks(), vec![], Effect::draw(1))
            .with_text("Whenever this creature attacks, draw a card."),
    )
}
