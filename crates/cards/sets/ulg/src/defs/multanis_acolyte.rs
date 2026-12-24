use crate::ids::MULTANIS_ACOLYTE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Multani's Acolyte: Echo {G}{G} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MULTANIS_ACOLYTE,
        "Multani's Acolyte",
        "{G}{G}",
        &["Elf"],
        2,
        1,
    )
    .with_ability(Ability::echo("{G}{G}"))
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(1))
            .with_text("When this creature enters, draw a card."),
    )
}
