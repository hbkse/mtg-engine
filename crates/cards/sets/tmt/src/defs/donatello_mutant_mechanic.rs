use crate::helpers::*;
use crate::ids::DONATELLO_MUTANT_MECHANIC;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Donatello, Mutant Mechanic: {T}: Put three +1/+1 counters on target artifact you control. If it isn't a creature, it becomes a 0/0 Robot creature in addition to its other types. Activate only as a sorcery.
// Whenever an artifact you control is put into a graveyard from the battlefield, if it had counters on it, put those counters on up to one target artifact or creature you control.
pub fn card() -> CardDefinition {
    let artifact_you_control = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
    };
    CardDefinition::creature(
        DONATELLO_MUTANT_MECHANIC,
        "Donatello, Mutant Mechanic",
        "{3}{U}",
        &["Mutant", "Ninja", "Turtle"],
        3,
        5,
    )
    .legendary()
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap],
            vec![TargetSpec::object(artifact_you_control())],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(3),
                },
                becomes_creature_if_not(Objects::Target(0), "Robot"),
            ]),
        )
        .with_text("{T}: Put three +1/+1 counters on target artifact you control. If it isn't a creature, it becomes a 0/0 Robot creature in addition to its other types. Activate only as a sorcery."),
    )
    .with_ability(
        // "If it had counters on it" is judged as the artifact last existed
        // on the battlefield (rule 603.10a), which can't change, so the
        // trigger's own filter says it.
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                artifact_you_control().with_any_counter(),
                FilterZone::Battlefield,
            ),
            vec![TargetSpec::object(artifact_or_creature().you_control()).optional()],
            Effect::PutItsCounters {
                from: Objects::Triggering,
                on: Objects::Target(0),
            },
        )
        .with_text("Whenever an artifact you control is put into a graveyard from the battlefield, if it had counters on it, put those counters on up to one target artifact or creature you control."),
    )
}
