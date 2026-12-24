use crate::ids::BURST_LIGHTNING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Burst Lightning: Kicker {4}. Burst Lightning deals 2 damage to any target. If this spell was kicked, it deals 4 damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BURST_LIGHTNING, "Burst Lightning", "{R}")
        .with_ability(Ability::kicker("{4}"))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::if_else(
                Condition::Kicked,
                Effect::damage(4, 0),
                Effect::damage(2, 0),
            ),
        )
}
