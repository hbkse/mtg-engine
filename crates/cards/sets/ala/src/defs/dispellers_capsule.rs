use crate::helpers::*;
use crate::ids::DISPELLERS_CAPSULE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dispeller's Capsule: {2}{W}, {T}, Sacrifice this artifact: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DISPELLERS_CAPSULE, "Dispeller's Capsule", "{W}").with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{2}{W}, {T}, Sacrifice this artifact: Destroy target artifact or enchantment."),
    )
}
