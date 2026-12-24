use crate::helpers::*;
use crate::ids::ICATIAN_MONEYCHANGER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Icatian Moneychanger: This creature enters with three credit counters on it.
// When this creature enters, it deals 3 damage to you.
// At the beginning of your upkeep, put a credit counter on this creature.
// Sacrifice this creature: You gain 1 life for each credit counter on this creature. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICATIAN_MONEYCHANGER,
        "Icatian Moneychanger",
        "{W}",
        &["Human"],
        0,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("credit"),
        count: Amount::Fixed(3),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::damage(3, PlayerRef::Controller),
        )
        .with_text("When this creature enters, it deals 3 damage to you."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            put_counters(Objects::This, named("credit"), 1),
        )
        .with_text("At the beginning of your upkeep, put a credit counter on this creature."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ])),
            ..ActivatedAbility::new(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("credit")),
                    },
                },
            )
        })
        .with_text("Sacrifice this creature: You gain 1 life for each credit counter on this creature. Activate only during your upkeep."),
    )
}
