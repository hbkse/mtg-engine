use crate::helpers::*;
use crate::ids::WEATHERED_WAYFARER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Weathered Wayfarer: {W}, {T}: Search your library for a land card, reveal it, put it into your hand, then shuffle. Activate only if an opponent controls more lands than you.
pub fn card() -> CardDefinition {
    let lands = ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(
        WEATHERED_WAYFARER,
        "Weathered Wayfarer",
        "{W}",
        &["Human", "Nomad", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(lands.clone().controlled_by_that_player())),
                        Box::new(count(lands.you_control())),
                    ),
                    n: 1,
                }),
            }),
            ..ActivatedAbility::new(
                vec![mana("{W}"), Cost::Tap],
                vec![],
                // Rule 701.23a: a search, then a shuffle.
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Hand,
                },
            )
        })
        .with_text("{W}, {T}: Search your library for a land card, reveal it, put it into your hand, then shuffle. Activate only if an opponent controls more lands than you."),
    )
}
