use crate::helpers::*;
use crate::ids::LAVABRINK_FLOODGATES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Lavabrink Floodgates: {T}: Add {R}{R}.
// At the beginning of each player's upkeep, that player may put a doom counter on this artifact or remove a doom counter from it. Then if it has three or more doom counters on it, sacrifice this artifact. When you do, it deals 6 damage to each creature.
pub fn card() -> CardDefinition {
    let doom = || named("doom");
    let doom_counters = |n| Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::Matching(ObjectFilter::attached_self()),
            what: Quantity::Counters(doom()),
        },
        n,
    };
    CardDefinition::artifact(LAVABRINK_FLOODGATES, "Lavabrink Floodgates", "{3}{R}")
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Red, ManaType::Red])),
        ))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::seq(vec![
                    // Rules 608.2c-d: that player chooses, and puts or removes
                    // the counter; with none there, only putting one is
                    // possible.
                    Effect::performed_by(
                        PlayerRef::Triggering,
                        Effect::if_else(
                            doom_counters(1),
                            Effect::Optional {
                                effect: Box::new(Effect::ChoiceOf(vec![
                                    put_counters(Objects::This, doom(), 1),
                                    Effect::RemoveCounters {
                                        from: Objects::This,
                                        counter: doom(),
                                        count: Amount::Fixed(1),
                                    },
                                ])),
                            },
                            Effect::Optional {
                                effect: Box::new(put_counters(Objects::This, doom(), 1)),
                            },
                        ),
                    ),
                    Effect::when(
                        doom_counters(3),
                        Effect::seq(vec![
                            Effect::sacrifice(Objects::This).named("sacrificed"),
                            Effect::when(
                                Condition::AmountAtLeast {
                                    amount: Amount::named("sacrificed"),
                                    n: 1,
                                },
                                // Rule 603.12: "when you do" is a reflexive trigger.
                                Effect::ReflexiveTrigger {
                                    targets: vec![],
                                    effect: Box::new(Effect::damage(
                                        6,
                                        DamageTo::Each(ObjectFilter::creature()),
                                    )),
                                },
                            ),
                        ]),
                    ),
                ]),
            )
            .with_text("At the beginning of each player's upkeep, that player may put a doom counter on this artifact or remove a doom counter from it. Then if it has three or more doom counters on it, sacrifice this artifact. When you do, it deals 6 damage to each creature."),
        )
}
