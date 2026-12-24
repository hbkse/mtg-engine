use crate::helpers::*;
use crate::ids::ROD_OF_RUIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Rod of Ruin: {3}, {T}: This artifact deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ROD_OF_RUIN, "Rod of Ruin", "{4}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{3}, {T}: This artifact deals 1 damage to any target."),
    )
}
