use crate::helpers::*;
use crate::ids::OVERGROWTH_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Overgrowth Elemental: When this creature enters, put a +1/+1 counter on another target Elemental you control.
// Whenever another creature you control dies, you gain 1 life. If that creature was an Elemental, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVERGROWTH_ELEMENTAL,
        "Overgrowth Elemental",
        "{2}{G}",
        &["Elemental"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Elemental")
                    .you_control()
                    .other(),
            )],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("When this creature enters, put a +1/+1 counter on another target Elemental you control."),
    )
    .with_ability(
        // "was" is as it last existed on the battlefield (rule 603.10a).
        Ability::triggered(
            Trigger::dies(creatures_you_control().other()),
            vec![],
            Effect::seq(vec![
                Effect::gain_life(1),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Elemental"),
                    },
                    plus_one_counter(Objects::This),
                ),
            ]),
        )
        .with_text("Whenever another creature you control dies, you gain 1 life. If that creature was an Elemental, put a +1/+1 counter on this creature."),
    )
}
