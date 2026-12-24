use crate::helpers::*;
use crate::ids::SKULL_CATAPULT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skull Catapult: {1}, {T}, Sacrifice a creature: This artifact deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SKULL_CATAPULT, "Skull Catapult", "{4}").with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::creature().you_control()),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{1}, {T}, Sacrifice a creature: This artifact deals 2 damage to any target."),
    )
}
