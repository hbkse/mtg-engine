use crate::helpers::*;
use crate::ids::HENRY_WU_INGEN_GENETICIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Henry Wu, InGen Geneticist: Henry Wu and other Human creatures you control have exploit. (When a creature with exploit enters, you may sacrifice a creature.)
// Whenever a creature you control exploits a non-Human creature, draw a card. If the exploited creature had power 3 or greater, create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HENRY_WU_INGEN_GENETICIST,
        "Henry Wu, InGen Geneticist",
        "{B}{G}{U}",
        &["Human", "Scientist"],
        1,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().any_of(vec![
            ObjectFilter::attached_self(),
            creatures_you_control().subtype("Human"),
        ]),
        ability: Box::new(Ability::exploit()),
    }))
    // Rule 702.110b.
    .with_ability(
        Ability::triggered(
            Trigger::creature_exploits(
                creatures_you_control(),
                ObjectFilter::creature().except(ObjectFilter::creature().subtype("Human")),
            ),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                // Rule 608.2h: its power as it last existed.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::TriggeringOther,
                            what: Quantity::Power,
                        },
                        n: 3,
                    },
                    Effect::create_tokens(token("rex", token_ids::TREASURE), 1),
                ),
            ]),
        )
        .with_text("Whenever a creature you control exploits a non-Human creature, draw a card. If the exploited creature had power 3 or greater, create a Treasure token."),
    )
}
