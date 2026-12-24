use crate::ids::FIREBENDING_LESSON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Firebending Lesson: Kicker {4} (You may pay an additional {4} as you cast this spell.)
// Firebending Lesson deals 2 damage to target creature. If this spell was kicked, it deals 5 damage to that creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIREBENDING_LESSON, "Firebending Lesson", "{R}")
        .with_subtypes(&["Lesson"])
        .with_ability(Ability::kicker("{4}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::if_else(
                Condition::Kicked,
                Effect::damage(5, 0),
                Effect::damage(2, 0),
            ),
        )
}
