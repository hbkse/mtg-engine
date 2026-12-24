use crate::ids::ANNUL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Annul: Counter target artifact or enchantment spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANNUL, "Annul", "{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().any_type(&[CardType::Artifact, CardType::Enchantment]),
        )],
        Effect::counter(0),
    )
}
