use crate::helpers::*;
use crate::ids::BOG_GLIDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Bog Glider: Flying
// {T}, Sacrifice a land: Search your library for a Mercenary permanent card with mana value 2 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOG_GLIDER, "Bog Glider", "{2}{B}", &["Human", "Mercenary"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeMatching(ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control())],
                vec![],
                Effect::search_library(
                    permanent_card(FilterZone::Library)
                        .subtype("Mercenary")
                        .max_mana_value(2),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("{T}, Sacrifice a land: Search your library for a Mercenary permanent card with mana value 2 or less, put it onto the battlefield, then shuffle."),
        )
}
