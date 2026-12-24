use crate::ids::SHIVAN_FIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Shivan Fire: Kicker {4} (You may pay an additional {4} as you cast this spell.)
// Shivan Fire deals 2 damage to target creature. If this spell was kicked, it deals 4 damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHIVAN_FIRE, "Shivan Fire", "{R}")
        .with_ability(Ability::kicker("{4}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::if_else(
                Condition::Kicked,
                Effect::damage(4, 0),
                Effect::damage(2, 0),
            ),
        )
}
