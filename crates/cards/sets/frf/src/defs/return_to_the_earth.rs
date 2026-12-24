use crate::ids::RETURN_TO_THE_EARTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Return to the Earth: Destroy target artifact, enchantment, or creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RETURN_TO_THE_EARTH, "Return to the Earth", "{3}{G}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().with_type(CardType::Artifact),
            ObjectFilter::permanent().with_type(CardType::Enchantment),
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        ]))],
        Effect::Destroy(Objects::Target(0)),
    )
}
