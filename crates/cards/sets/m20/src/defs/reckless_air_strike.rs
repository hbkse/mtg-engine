use crate::ids::RECKLESS_AIR_STRIKE;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reckless Air Strike: Choose one —
// • Reckless Air Strike deals 3 damage to target creature with flying.
// • Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RECKLESS_AIR_STRIKE, "Reckless Air Strike", "{R}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Flying),
            )],
            Effect::damage(3, 0),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
