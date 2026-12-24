use crate::ids::CAPTAIN_SISAY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Captain Sisay: {T}: Search your library for a legendary card, reveal that card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CAPTAIN_SISAY, "Captain Sisay", "{2}{G}{W}", &["Human", "Soldier"], 2, 2)
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().supertype(Supertype::Legendary),
                1,
                CardDestination::Hand,
            ),
        )
        .with_text("{T}: Search your library for a legendary card, reveal that card, put it into your hand, then shuffle."),
    )
}
