use crate::helpers::*;
use crate::ids::DRIFTGLOOM_COYOTE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Driftgloom Coyote: When this creature enters, exile target creature an opponent controls until this creature leaves the battlefield. If that creature had power 2 or less, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRIFTGLOOM_COYOTE,
        "Driftgloom Coyote",
        "{3}{W}{W}",
        &["Elemental", "Coyote"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::seq(vec![
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
                // Judged by the power it last had on the battlefield (608.2h).
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any)
                            .max_power(2),
                    },
                    Effect::plus_one_counters_on_self(1),
                ),
            ]),
        )
        .with_text("When this creature enters, exile target creature an opponent controls until this creature leaves the battlefield. If that creature had power 2 or less, put a +1/+1 counter on this creature."),
    )
}
