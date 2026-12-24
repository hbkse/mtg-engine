use crate::ids::RADIANT_PURGE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Radiant Purge: Exile target multicolored creature or multicolored enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RADIANT_PURGE, "Radiant Purge", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::creature().multicolored(),
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .multicolored(),
        ]))],
        Effect::exile(Objects::Target(0)),
    )
}
