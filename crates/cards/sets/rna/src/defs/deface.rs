use crate::ids::DEFACE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deface: Choose one —
// • Destroy target artifact.
// • Destroy target creature with defender.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEFACE, "Deface", "{R}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Defender),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
