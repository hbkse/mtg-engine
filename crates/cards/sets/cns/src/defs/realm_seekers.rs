use crate::helpers::*;
use crate::ids::REALM_SEEKERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Realm Seekers: This creature enters with X +1/+1 counters on it, where X is the total number of cards in all players' hands.
// {2}{G}, Remove a +1/+1 counter from this creature: Search your library for a land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REALM_SEEKERS,
        "Realm Seekers",
        "{4}{G}{G}",
        &["Elf", "Scout"],
        0,
        0,
    )
    .with_ability(enters_with_plus_one_counters(count(
        ObjectFilter::card_in_hand().for_any_player(),
    )))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}"), remove_plus_one_counter()],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Land),
                1,
                CardDestination::Hand,
            ),
        )
        .with_text("{2}{G}, Remove a +1/+1 counter from this creature: Search your library for a land card, reveal it, put it into your hand, then shuffle."),
    )
}
