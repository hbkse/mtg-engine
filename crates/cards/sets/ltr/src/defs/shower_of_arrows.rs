use crate::ids::SHOWER_OF_ARROWS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shower of Arrows: Destroy target artifact, enchantment, or creature with flying. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHOWER_OF_ARROWS, "Shower of Arrows", "{2}{G}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().with_type(CardType::Artifact),
            ObjectFilter::permanent().with_type(CardType::Enchantment),
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        ]))],
        Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::scry(1)]),
    )
}
