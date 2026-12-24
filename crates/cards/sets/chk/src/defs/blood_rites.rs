use crate::helpers::*;
use crate::ids::BLOOD_RITES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Blood Rites: {1}{R}, Sacrifice a creature: This enchantment deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BLOOD_RITES, "Blood Rites", "{3}{R}{R}").with_ability(
        Ability::activated(
            vec![
                mana("{1}{R}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{1}{R}, Sacrifice a creature: This enchantment deals 2 damage to any target."),
    )
}
