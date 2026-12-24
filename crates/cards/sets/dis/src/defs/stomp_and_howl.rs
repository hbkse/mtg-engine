use crate::ids::STOMP_AND_HOWL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stomp and Howl: Destroy target artifact and target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STOMP_AND_HOWL, "Stomp and Howl", "{2}{G}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact)),
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Enchantment))
                .separate_word(),
        ],
        Effect::Destroy(Objects::EachTarget),
    )
}
