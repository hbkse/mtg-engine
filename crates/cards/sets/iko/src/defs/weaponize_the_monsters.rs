use crate::helpers::*;
use crate::ids::WEAPONIZE_THE_MONSTERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Weaponize the Monsters: {2}, Sacrifice a creature: This enchantment deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WEAPONIZE_THE_MONSTERS, "Weaponize the Monsters", "{R}")
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::SacrificeMatching(creatures_you_control()),
                ],
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text("{2}, Sacrifice a creature: This enchantment deals 2 damage to any target."),
        )
}
