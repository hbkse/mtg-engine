use crate::ids::IONAS_JUDGMENT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Iona's Judgment: Exile target creature or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IONAS_JUDGMENT, "Iona's Judgment", "{4}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Enchantment]),
        )],
        Effect::exile(Objects::Target(0)),
    )
}
