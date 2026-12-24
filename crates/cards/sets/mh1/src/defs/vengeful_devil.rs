use crate::helpers::*;
use crate::ids::VENGEFUL_DEVIL;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Vengeful Devil: Haste
// Morbid — {T}: This creature deals 1 damage to any target. Activate only if a creature died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VENGEFUL_DEVIL, "Vengeful Devil", "{1}{R}", &["Devil"], 1, 1)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::creature_died_this_turn()),
                ..ActivatedAbility::new(
                    vec![Cost::Tap],
                    vec![TargetSpec::any_target()],
                    Effect::damage(1, 0),
                )
            })
            .with_text("Morbid — {T}: This creature deals 1 damage to any target. Activate only if a creature died this turn."),
        )
}
