use crate::ids::PEACE_AND_QUIET;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Peace and Quiet: Destroy two target enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PEACE_AND_QUIET, "Peace and Quiet", "{1}{W}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Enchantment)),
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Enchantment))
                .different_from_target(0),
        ],
        Effect::Destroy(Objects::EachTarget),
    )
}
