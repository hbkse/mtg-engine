use crate::helpers::*;
use crate::ids::DEFIANT_FALCON;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::FilterZone;

// Defiant Falcon: Flying
// {4}, {T}: Search your library for a Rebel permanent card with mana value 3 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFIANT_FALCON,
        "Defiant Falcon",
        "{1}{W}",
        &["Rebel", "Bird"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![],
            Effect::search_library(
                permanent_card(FilterZone::Library)
                    .subtype("Rebel")
                    .max_mana_value(3),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{4}, {T}: Search your library for a Rebel permanent card with mana value 3 or less, put it onto the battlefield, then shuffle."),
    )
}
