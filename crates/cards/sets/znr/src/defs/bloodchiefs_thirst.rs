use crate::helpers::*;
use crate::ids::BLOODCHIEFS_THIRST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bloodchief's Thirst: Kicker {2}{B}
// Destroy target creature or planeswalker with mana value 2 or less. If this spell was kicked, instead destroy target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLOODCHIEFS_THIRST, "Bloodchief's Thirst", "{B}")
        .with_ability(Ability::kicker("{2}{B}"))
        .spell(
            vec![
                TargetSpec::object(creature_or_planeswalker().max_mana_value(2)).unless_kicked(),
                TargetSpec::object(creature_or_planeswalker()).if_kicked(),
            ],
            Effect::if_else(
                Condition::Kicked,
                Effect::Destroy(Objects::Target(0)),
                Effect::Destroy(Objects::Target(0)),
            ),
        )
}
