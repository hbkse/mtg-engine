use crate::helpers::*;
use crate::ids::HONORED_KNIGHT_CAPTAIN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Honored Knight-Captain: When this creature enters, create a 1/1 white Human Soldier creature token.
// {4}{W}{W}, Sacrifice this creature: Search your library for an Equipment card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HONORED_KNIGHT_CAPTAIN,
        "Honored Knight-Captain",
        "{1}{W}",
        &["Human", "Advisor", "Knight"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("eoe", token_ids::HUMAN_SOLDIER_1_1_WHITE),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 white Human Soldier creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{W}{W}"), Cost::SacrificeThis],
            vec![],
            Effect::search_library(ObjectFilter::card_in_library().subtype("Equipment"), 1, CardDestination::Battlefield),
        )
        .with_text("{4}{W}{W}, Sacrifice this creature: Search your library for an Equipment card, put it onto the battlefield, then shuffle."),
    )
}
