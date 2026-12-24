use crate::helpers::*;
use crate::ids::SAPRAZZAN_BREAKER;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Saprazzan Breaker: {U}: Mill a card. If a land card was milled this way, this creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAPRAZZAN_BREAKER,
        "Saprazzan Breaker",
        "{4}{U}",
        &["Beast"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                }
                .named("milled"),
                Effect::when(
                    // Rule 701.17d: any of them, if several were milled.
                    one_exists(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .among(Objects::named("milled"))
                            .with_type(CardType::Land),
                    ),
                    Effect::restrict(Objects::This, Restriction::CantBeBlocked),
                ),
            ]),
        )
        .with_text("{U}: Mill a card. If a land card was milled this way, this creature can't be blocked this turn."),
    )
}
