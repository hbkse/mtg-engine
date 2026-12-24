use crate::helpers::*;
use crate::ids::CAPTAIN_AMERICA_LIBERATOR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Captain America, Liberator: When Captain America enters, you may search your library for an Equipment card with mana value 3 or less, put it onto the battlefield, then shuffle.
// Whenever Captain America attacks, for each Equipment attached to him, create a 1/1 white Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_AMERICA_LIBERATOR,
        "Captain America, Liberator",
        "{3}{W}{W}",
        &["Human", "Soldier", "Hero"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library()
                    .subtype("Equipment")
                    .max_mana_value(3),
                1,
                CardDestination::Battlefield,
            )),
        })
        .with_text("When Captain America enters, you may search your library for an Equipment card with mana value 3 or less, put it onto the battlefield, then shuffle."),
    )
    .with_ability(
        Ability::when_attacks(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("msc", token_ids::SOLDIER_1_1_WHITE),
            // Rule 608.2h: as he last existed if he has left the battlefield.
            Amount::Quantity {
                of: Objects::This,
                what: Quantity::AttachedWhenItLeft(ObjectFilter::permanent().subtype("Equipment")),
            },
        ))
        .with_text("Whenever Captain America attacks, for each Equipment attached to him, create a 1/1 white Soldier creature token."),
    )
}
