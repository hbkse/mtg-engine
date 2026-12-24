use crate::helpers::*;
use crate::ids::RATHI_INTIMIDATOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::FilterZone;

// Rathi Intimidator: Fear
// {2}, {T}: Search your library for a Mercenary permanent card with mana value 2 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RATHI_INTIMIDATOR, "Rathi Intimidator", "{1}{B}{B}", &["Phyrexian", "Horror", "Mercenary"], 2, 1)
    .with_keywords(&[Keyword::Fear])
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::search_library(
                permanent_card(FilterZone::Library)
                    .subtype("Mercenary")
                    .max_mana_value(2),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{2}, {T}: Search your library for a Mercenary permanent card with mana value 2 or less, put it onto the battlefield, then shuffle."),
    )
}
