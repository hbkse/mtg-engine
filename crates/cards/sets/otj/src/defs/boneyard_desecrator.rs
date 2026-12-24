use crate::helpers::*;
use crate::ids::BONEYARD_DESECRATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Boneyard Desecrator: Menace
// {1}{B}, Sacrifice another creature: Put a +1/+1 counter on this creature. If an outlaw was sacrificed this way, create a Treasure token. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONEYARD_DESECRATOR,
        "Boneyard Desecrator",
        "{3}{B}",
        &["Zombie", "Mercenary"],
        3,
        4,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::SacrificeMatching(ObjectFilter::creature().other()),
            ],
            vec![],
            Effect::seq(vec![
                plus_one_counter_on(Objects::This),
                // Rule 608.2h: judged as it last existed (a token is gone).
                Effect::when(
                    Condition::Matches {
                        what: Objects::PaidForCost,
                        filter: ObjectFilter::in_zone(FilterZone::Any).with(outlaw()),
                    },
                    Effect::create_tokens(token("otj", token_ids::TREASURE), 1),
                ),
            ]),
        )
        .with_text("{1}{B}, Sacrifice another creature: Put a +1/+1 counter on this creature. If an outlaw was sacrificed this way, create a Treasure token."),
    )
}
