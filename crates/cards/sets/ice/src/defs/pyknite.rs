use crate::helpers::ice_age::draw_next_upkeep;
use crate::ids::PYKNITE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Pyknite: When this creature enters, draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PYKNITE, "Pyknite", "{2}{G}", &["Ouphe"], 1, 1).with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], draw_next_upkeep()).with_text(
            "When this creature enters, draw a card at the beginning of the next turn's upkeep.",
        ),
    )
}
