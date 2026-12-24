use crate::ids::BROKEN_WINGS;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Broken Wings: Destroy target artifact, enchantment, or creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BROKEN_WINGS, "Broken Wings", "{2}{G}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().with_type(Artifact),
            ObjectFilter::permanent().with_type(Enchantment),
            ObjectFilter::creature().with_keyword(Flying),
        ]))],
        Effect::Destroy(Objects::Target(0)),
    )
}
