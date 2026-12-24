use crate::helpers::*;
use crate::ids::OVERSEER_OF_VAULT_76;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Overseer of Vault 76: First Contact — Whenever Overseer of Vault 76 or another creature you control with power 3 or less enters, put a quest counter on Overseer of Vault 76.
// At the beginning of combat on your turn, you may remove three quest counters from among permanents you control. When you do, put a +1/+1 counter on each creature you control and they gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    let quest = || named("quest");
    CardDefinition::creature(OVERSEER_OF_VAULT_76, "Overseer of Vault 76", "{2}{W}", &["Human", "Advisor"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    creatures_you_control().max_power(3),
                ])),
                vec![],
                put_counters(Objects::This, quest(), 1),
            )
            .with_text("First Contact — Whenever Overseer of Vault 76 or another creature you control with power 3 or less enters, put a quest counter on Overseer of Vault 76."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                // Exactly three, or none (608.2d: with fewer there's no choice).
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(ObjectFilter::permanent().you_control()),
                            what: Aggregate::TotalCounters(quest()),
                        },
                        n: 3,
                    },
                    may(Effect::seq(vec![
                        Effect::remove_n_counters_from_among(
                            3,
                            quest(),
                            Objects::Matching(ObjectFilter::permanent().you_control()),
                        ),
                        Effect::ReflexiveTrigger {
                            targets: vec![],
                            effect: Box::new(Effect::seq(vec![
                                plus_one_counter(Objects::Matching(creatures_you_control())),
                                Effect::gain_keyword(
                                    Objects::Matching(creatures_you_control()),
                                    Keyword::Vigilance,
                                ),
                            ])),
                        },
                    ])),
                ),
            )
            .with_text("At the beginning of combat on your turn, you may remove three quest counters from among permanents you control. When you do, put a +1/+1 counter on each creature you control and they gain vigilance until end of turn."),
        )
}
