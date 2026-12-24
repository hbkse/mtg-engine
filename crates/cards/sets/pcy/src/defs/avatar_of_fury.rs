use crate::helpers::*;
use crate::ids::AVATAR_OF_FURY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Avatar of Fury: If an opponent controls seven or more lands, this spell costs {6} less to cast.
// Flying
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVATAR_OF_FURY,
        "Avatar of Fury",
        "{6}{R}{R}",
        &["Avatar"],
        6,
        6,
    )
    // Rule 601.2f: a cost reduction applied as the spell is cast.
    .with_ability(Ability::CostsLess {
        amount: 6,
        per: None,
        condition: Some(Condition::ForAnyPlayer {
            players: PlayerRef::EachOpponent,
            condition: Box::new(Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .controlled_by_that_player(),
                ),
                n: 7,
            }),
        }),
    })
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
