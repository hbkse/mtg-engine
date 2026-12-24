use crate::ids::DEMYSTIFY;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Demystify: Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEMYSTIFY, "Demystify", "{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(Enchantment),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
