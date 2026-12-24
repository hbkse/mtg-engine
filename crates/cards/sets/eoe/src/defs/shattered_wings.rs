use crate::ids::SHATTERED_WINGS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shattered Wings: Destroy target artifact, enchantment, or creature with flying. Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHATTERED_WINGS, "Shattered Wings", "{2}{G}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().any_type(&[Artifact, Enchantment]),
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        ]))],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::surveil(1),
        ]),
    )
}
