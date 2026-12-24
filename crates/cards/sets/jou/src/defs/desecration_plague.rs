use crate::ids::DESECRATION_PLAGUE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Desecration Plague: Destroy target enchantment or land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DESECRATION_PLAGUE, "Desecration Plague", "{3}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[Enchantment, Land]),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
