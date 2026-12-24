use crate::ids::AURA_FRACTURE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aura Fracture: Sacrifice a land: Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AURA_FRACTURE, "Aura Fracture", "{2}{W}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Sacrifice a land: Destroy target enchantment."),
    )
}
