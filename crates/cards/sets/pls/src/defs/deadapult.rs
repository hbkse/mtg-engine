use crate::helpers::*;
use crate::ids::DEADAPULT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deadapult: {R}, Sacrifice a Zombie: This enchantment deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEADAPULT, "Deadapult", "{2}{R}").with_ability(
        Ability::activated(
            vec![
                mana("{R}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Zombie")),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{R}, Sacrifice a Zombie: This enchantment deals 2 damage to any target."),
    )
}
