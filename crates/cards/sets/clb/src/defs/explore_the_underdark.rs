use crate::ids::EXPLORE_THE_UNDERDARK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Explore the Underdark: Search your library for up to two basic land cards and/or Gate cards, put them onto the battlefield tapped, then shuffle.
// You take the initiative.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXPLORE_THE_UNDERDARK, "Explore the Underdark", "{4}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::search_library(
                ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::basic_land_card_in_library(),
                    ObjectFilter::card_in_library().subtype("Gate"),
                ]),
                2,
                CardDestination::BattlefieldTapped,
            ),
            Effect::take_the_initiative(),
        ]),
    )
}
