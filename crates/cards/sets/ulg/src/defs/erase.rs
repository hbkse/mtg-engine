use crate::ids::ERASE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Erase: Exile target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ERASE, "Erase", "{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(Enchantment),
        )],
        Effect::exile(Objects::Target(0)),
    )
}
