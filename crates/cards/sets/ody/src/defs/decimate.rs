use crate::helpers::*;
use crate::ids::DECIMATE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Decimate: Destroy target artifact, target creature, target enchantment, and target land. (You can't cast this spell unless you have legal choices for all its targets.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DECIMATE, "Decimate", "{2}{R}{G}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact)),
            TargetSpec::creature().separate_word(),
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Enchantment))
                .separate_word(),
            target_land().separate_word(),
        ],
        Effect::Destroy(Objects::EachTarget),
    )
}
