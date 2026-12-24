use crate::helpers::*;
use crate::ids::CATERAN_SLAVER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::FilterZone;

// Cateran Slaver: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
// {5}, {T}: Search your library for a Mercenary permanent card with mana value 5 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CATERAN_SLAVER, "Cateran Slaver", "{4}{B}{B}", &["Horror", "Mercenary"], 5, 5)
        .with_keywords(&[Keyword::Swampwalk])
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap],
                vec![],
                Effect::search_library(
                    permanent_card(FilterZone::Library)
                        .subtype("Mercenary")
                        .max_mana_value(5),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("{5}, {T}: Search your library for a Mercenary permanent card with mana value 5 or less, put it onto the battlefield, then shuffle."),
        )
}
