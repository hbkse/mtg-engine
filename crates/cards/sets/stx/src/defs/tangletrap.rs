use crate::ids::TANGLETRAP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tangletrap: Choose one —
// • Tangletrap deals 5 damage to target creature with flying.
// • Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TANGLETRAP, "Tangletrap", "{1}{G}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::damage(5, 0),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
