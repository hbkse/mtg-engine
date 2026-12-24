use crate::helpers::*;
use crate::ids::PAWPATCH_RECRUIT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{Predicate, TargetSpec};

// Pawpatch Recruit: Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// Trample
// Whenever a creature you control becomes the target of a spell or ability an opponent controls, put a +1/+1 counter on target creature you control other than that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PAWPATCH_RECRUIT,
        "Pawpatch Recruit",
        "{G}",
        &["Rabbit", "Warrior"],
        2,
        1,
    )
    .offspring("{2}")
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::targeted(creatures_you_control(), Who::Opponent),
            // Rule 603.3d: "other than that creature" is the creature that
            // was targeted.
            vec![TargetSpec::object(
                creatures_you_control().with(Predicate::Not(Box::new(Predicate::Is(Objects::TriggeringOther)))),
            )],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("Whenever a creature you control becomes the target of a spell or ability an opponent controls, put a +1/+1 counter on target creature you control other than that creature."),
    )
}
