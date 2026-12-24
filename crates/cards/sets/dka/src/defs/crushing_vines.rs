use crate::ids::CRUSHING_VINES;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crushing Vines: Choose one —
// • Destroy target creature with flying.
// • Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRUSHING_VINES, "Crushing Vines", "{2}{G}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
