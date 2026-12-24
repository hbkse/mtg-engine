use crate::helpers::*;
use crate::ids::LESSER_WEREWOLF;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Lesser Werewolf: {B}: If this creature's power is 1 or more, it gets -1/-0 until end of turn and put a -0/-1 counter on target creature blocking or blocked by this creature. Activate only during the declare blockers step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LESSER_WEREWOLF,
        "Lesser Werewolf",
        "{3}{B}",
        &["Werewolf"],
        2,
        4,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::DuringStep(Step::DeclareBlockers)),
            ..ActivatedAbility::new(
                vec![mana("{B}")],
                vec![TargetSpec::object(
                    ObjectFilter::creature().in_combat_with_source(),
                )],
                Effect::when(
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::creature().min_power(1),
                    },
                    Effect::seq(vec![
                        Effect::pump_self(-1, 0),
                        put_counters(Objects::Target(0), CounterKind::power_toughness(0, -1), 1),
                    ]),
                ),
            )
        })
        .with_text("{B}: If this creature's power is 1 or more, it gets -1/-0 until end of turn and put a -0/-1 counter on target creature blocking or blocked by this creature. Activate only during the declare blockers step."),
    )
}
