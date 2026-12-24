use crate::helpers::*;
use crate::ids::ANGELIC_SHIELD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Angelic Shield: Creatures you control get +0/+1.
// Sacrifice this enchantment: Return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ANGELIC_SHIELD, "Angelic Shield", "{W}{U}")
        .with_ability(Ability::anthem(creatures_you_control(), 0, 1))
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("Sacrifice this enchantment: Return target creature to its owner's hand."),
        )
}
