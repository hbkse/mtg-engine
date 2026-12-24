use crate::ids::FIRE_OF_ORTHANC;
use mtg_engine_core::ability::{Keyword, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fire of Orthanc: Destroy target artifact or land. Creatures without flying can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FIRE_OF_ORTHANC, "Fire of Orthanc", "{3}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Land]),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Rule 611.2c: a rules change, covering every creature without
            // flying this turn, not only those there as it resolved.
            Effect::restrict(
                Objects::Matching(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                Restriction::CantBlock,
            ),
        ]),
    )
}
