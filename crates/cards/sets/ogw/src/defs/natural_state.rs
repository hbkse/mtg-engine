use crate::ids::NATURAL_STATE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Natural State: Destroy target artifact or enchantment with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NATURAL_STATE, "Natural State", "{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .with_type(CardType::Enchantment)
                .max_mana_value(3),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
