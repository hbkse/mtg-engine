use crate::ids::SHOOT_DOWN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shoot Down: Exile target artifact, enchantment, or creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHOOT_DOWN, "Shoot Down", "{3}{G}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        ]))],
        Effect::exile(Objects::Target(0)),
    )
}
