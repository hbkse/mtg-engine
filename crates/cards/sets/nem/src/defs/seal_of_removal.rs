use crate::ids::SEAL_OF_REMOVAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Seal of Removal: Sacrifice this enchantment: Return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SEAL_OF_REMOVAL, "Seal of Removal", "{U}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Sacrifice this enchantment: Return target creature to its owner's hand."),
    )
}
