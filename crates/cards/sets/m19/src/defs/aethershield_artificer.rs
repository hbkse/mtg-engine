use crate::helpers::*;
use crate::ids::AETHERSHIELD_ARTIFICER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{Predicate, TargetSpec};
use mtg_engine_core::turn::Step;

// Aethershield Artificer: At the beginning of combat on your turn, target artifact creature you control gets +2/+2 and gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHERSHIELD_ARTIFICER,
        "Aethershield Artificer",
        "{3}{W}",
        &["Dwarf", "Artificer"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
            )],
            pump_and_grant(0, 2, 2, Keyword::Indestructible),
        )
        .with_text("At the beginning of combat on your turn, target artifact creature you control gets +2/+2 and gains indestructible until end of turn."),
    )
}
