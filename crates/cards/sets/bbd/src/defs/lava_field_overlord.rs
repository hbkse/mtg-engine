use crate::helpers::*;
use crate::ids::LAVA_FIELD_OVERLORD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Lava-Field Overlord: Assist (Another player can pay up to {7} of this spell's cost.)
// Flying
// When this creature enters, it deals 4 damage to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAVA_FIELD_OVERLORD,
        "Lava-Field Overlord",
        "{7}{R}{R}",
        &["Dragon"],
        5,
        4,
    )
    .with_ability(Ability::assist())
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::damage(4, 0),
        )
        .with_text(
            "When this creature enters, it deals 4 damage to target creature an opponent controls.",
        ),
    )
}
