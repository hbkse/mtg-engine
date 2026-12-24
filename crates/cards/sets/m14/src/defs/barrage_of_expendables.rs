use crate::helpers::*;
use crate::ids::BARRAGE_OF_EXPENDABLES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Barrage of Expendables: {R}, Sacrifice a creature: This enchantment deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BARRAGE_OF_EXPENDABLES, "Barrage of Expendables", "{R}")
        .with_ability(
            Ability::activated(
                vec![
                    mana("{R}"),
                    Cost::SacrificeMatching(ObjectFilter::creature()),
                ],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{R}, Sacrifice a creature: This enchantment deals 1 damage to any target."),
        )
}
