use crate::helpers::*;
use crate::ids::ALADDINS_RING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Aladdin's Ring: {8}, {T}: This artifact deals 4 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ALADDINS_RING, "Aladdin's Ring", "{8}").with_ability(
        Ability::activated(
            vec![mana("{8}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(4, 0),
        )
        .with_text("{8}, {T}: This artifact deals 4 damage to any target."),
    )
}
