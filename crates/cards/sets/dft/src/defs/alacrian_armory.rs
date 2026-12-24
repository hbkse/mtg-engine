use crate::helpers::*;
use crate::ids::ALACRIAN_ARMORY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Alacrian Armory: Creatures you control get +0/+1 and have vigilance.
// At the beginning of combat on your turn, choose up to one target Mount or Vehicle you control. Until end of turn, that permanent becomes saddled if it's a Mount and becomes an artifact creature if it's a Vehicle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ALACRIAN_ARMORY, "Alacrian Armory", "{3}{W}")
        .with_ability(Ability::anthem(creatures_you_control(), 0, 1))
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Vigilance))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(mount_or_vehicle().you_control()).optional()],
                Effect::seq(vec![
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::permanent().subtype("Mount"),
                        },
                        Effect::BecomeSaddled(Objects::Target(0)),
                    ),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::permanent().subtype("Vehicle"),
                        },
                        becomes_artifact_creature(Objects::Target(0), true),
                    ),
                ]),
            )
            .with_text("At the beginning of combat on your turn, choose up to one target Mount or Vehicle you control. Until end of turn, that permanent becomes saddled if it's a Mount and becomes an artifact creature if it's a Vehicle."),
        )
}
