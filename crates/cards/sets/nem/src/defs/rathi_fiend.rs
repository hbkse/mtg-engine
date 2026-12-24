use crate::helpers::*;
use crate::ids::RATHI_FIEND;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::FilterZone;

// Rathi Fiend: When this creature enters, each player loses 3 life.
// {3}, {T}: Search your library for a Mercenary permanent card with mana value 3 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RATHI_FIEND, "Rathi Fiend", "{3}{B}", &["Phyrexian", "Horror", "Mercenary"], 2, 2)
    .with_ability(
        Ability::when_enters(lose(3, PlayerRef::EachPlayer))
            .with_text("When this creature enters, each player loses 3 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![],
            Effect::search_library(
                permanent_card(FilterZone::Library)
                    .subtype("Mercenary")
                    .max_mana_value(3),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{3}, {T}: Search your library for a Mercenary permanent card with mana value 3 or less, put it onto the battlefield, then shuffle."),
    )
}
