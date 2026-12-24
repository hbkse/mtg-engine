use crate::helpers::*;
use crate::ids::TORCH_THE_TOWER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Torch the Tower: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// Torch the Tower deals 2 damage to target creature or planeswalker. If this spell was bargained, instead it deals 3 damage to that permanent and you scry 1.
// If a permanent dealt damage by Torch the Tower would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TORCH_THE_TOWER, "Torch the Tower", "{R}")
        .with_ability(Ability::bargain())
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::seq(vec![
                Effect::if_else(
                    Condition::bargained(),
                    Effect::seq(vec![Effect::damage(3, 0), Effect::scry(1)]),
                    Effect::damage(2, 0),
                ),
                // Only a permanent it actually dealt damage to (none if the
                // damage was prevented).
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().damaged_by_source(),
                    },
                    exile_instead_of_dying(0),
                ),
            ]),
        )
}
