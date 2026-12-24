use crate::helpers::*;
use crate::ids::SEEDPOD_SQUIRE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{Predicate, TargetSpec};

// Seedpod Squire: Flying
// Whenever this creature attacks, target creature you control without flying gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEEDPOD_SQUIRE,
        "Seedpod Squire",
        "{3}{W/U}",
        &["Bird", "Scout"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                creatures_you_control().with(Predicate::Not(Box::new(Predicate::Keyword(
                    Keyword::Flying,
                )))),
            )],
            Effect::pump(0, 1, 1),
        )
        .with_text("Whenever this creature attacks, target creature you control without flying gets +1/+1 until end of turn."),
    )
}
