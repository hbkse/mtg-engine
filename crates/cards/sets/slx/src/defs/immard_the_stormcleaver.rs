use crate::helpers::*;
use crate::ids::IMMARD_THE_STORMCLEAVER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Immard, the Stormcleaver: Whenever Immard, the Stormcleaver enters or attacks, put a charge counter on it or remove one from it. When you remove a counter this way, choose one —
// • Immard deals 4 damage to any target.
// • Immard gains lifelink and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IMMARD_THE_STORMCLEAVER, "Immard, the Stormcleaver", "{1}{U}{R}{W}", &["Human", "Soldier"], 4, 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![],
                Effect::seq(vec![
                    // Rule 608.2d: with no charge counter on it, removing one
                    // can't be chosen.
                    Effect::If {
                        condition: Condition::Matches {
                            what: Objects::This,
                            filter: ObjectFilter::permanent().with_counter(named("charge")),
                        },
                        then: Box::new(Effect::ChoiceOf(vec![
                            put_counters(Objects::This, named("charge"), 1),
                            Effect::RemoveCounters {
                                from: Objects::This,
                                counter: named("charge"),
                                count: Amount::Fixed(1),
                            }
                            .named("removed"),
                        ])),
                        otherwise: Some(Box::new(put_counters(Objects::This, named("charge"), 1))),
                    },
                    // Rule 603.12: a reflexive trigger, its mode and target
                    // chosen as it goes on the stack.
                    Effect::when(
                        Condition::AmountAtLeast { amount: Amount::named("removed"), n: 1 },
                        Effect::reflexive_modal(
                            vec![
                                (vec![TargetSpec::any_target()], Effect::damage(4, DamageTo::Target(0))),
                                (
                                    vec![],
                                    Effect::seq(vec![Effect::gain_keyword(Objects::This, Keyword::Lifelink), Effect::gain_keyword(Objects::This, Keyword::Indestructible)]),
                                ),
                            ],
                            Amount::Fixed(1),
                            false,
                        ),
                    ),
                ]),
            )
            .with_text("Whenever Immard, the Stormcleaver enters or attacks, put a charge counter on it or remove one from it. When you remove a counter this way, choose one —\n• Immard deals 4 damage to any target.\n• Immard gains lifelink and indestructible until end of turn."),
        )
}
