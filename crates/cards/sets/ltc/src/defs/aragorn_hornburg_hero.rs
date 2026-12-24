use crate::helpers::*;
use crate::ids::ARAGORN_HORNBURG_HERO;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Aragorn, Hornburg Hero: Attacking creatures you control have first strike and renown 1. (When a creature with renown 1 deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)
// Whenever a renowned creature you control deals combat damage to a player, double the number of +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARAGORN_HORNBURG_HERO,
        "Aragorn, Hornburg Hero",
        "{1}{R}{G}{W}",
        &["Human", "Soldier"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::grant(
        creatures_you_control().attacking(),
        Keyword::FirstStrike,
    ))
    .with_ability(have(creatures_you_control().attacking(), Ability::renown(1)))
    .with_ability(
        Ability::triggered(
            // Renowned as it deals the damage (rule 603.2).
            Trigger::deals_damage(
                creatures_you_control().renowned(true),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::DoubleCounters {
                on: Objects::Triggering,
                counter: Some(CounterKind::PlusOnePlusOne),
            },
        )
        .with_text("Whenever a renowned creature you control deals combat damage to a player, double the number of +1/+1 counters on it."),
    )
}
