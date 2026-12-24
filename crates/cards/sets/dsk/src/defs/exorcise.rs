use crate::ids::EXORCISE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Exorcise: Exile target artifact, enchantment, or creature with power 4 or greater.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::sorcery(EXORCISE, "Exorcise", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            any().with_type(CardType::Artifact),
            any().with_type(CardType::Enchantment),
            any().with_type(CardType::Creature).min_power(4),
        ]))],
        Effect::exile(Objects::Target(0)),
    )
}
