use crate::helpers::*;
use crate::ids::CATERAN_ENFORCER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::FilterZone;

// Cateran Enforcer: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// {4}, {T}: Search your library for a Mercenary permanent card with mana value 4 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CATERAN_ENFORCER, "Cateran Enforcer", "{3}{B}{B}", &["Horror", "Mercenary"], 4, 3)
        .with_keywords(&[Keyword::Fear])
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::search_library(
                    permanent_card(FilterZone::Library)
                        .subtype("Mercenary")
                        .max_mana_value(4),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("{4}, {T}: Search your library for a Mercenary permanent card with mana value 4 or less, put it onto the battlefield, then shuffle."),
        )
}
