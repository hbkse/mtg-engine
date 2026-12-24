use crate::helpers::*;
use crate::ids::ACADEMY_ELITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Academy Elite: This creature enters with X +1/+1 counters on it, where X is the number of instant and sorcery cards in all graveyards.
// {2}{U}, Remove a +1/+1 counter from this creature: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACADEMY_ELITE,
        "Academy Elite",
        "{3}{U}",
        &["Human", "Wizard"],
        0,
        0,
    )
    .with_ability(enters_with_plus_one_counters(count(
        ObjectFilter::card_in_graveyard().any_type(&[CardType::Instant, CardType::Sorcery]),
    )))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}"), remove_plus_one_counter()],
            vec![],
            loot(),
        )
        .with_text(
            "{2}{U}, Remove a +1/+1 counter from this creature: Draw a card, then discard a card.",
        ),
    )
}
