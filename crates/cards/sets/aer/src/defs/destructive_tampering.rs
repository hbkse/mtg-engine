use crate::ids::DESTRUCTIVE_TAMPERING;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Destructive Tampering: Choose one —
// • Destroy target artifact.
// • Creatures without flying can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DESTRUCTIVE_TAMPERING, "Destructive Tampering", "{2}{R}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![],
            // Rule 611.2c: it changes the rules rather than characteristics,
            // so it covers every creature without flying this turn, whenever
            // it has no flying (not only those there as it resolved).
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature().without_keyword(Flying),
                restriction: Restriction::CantBlock,
            })]),
        ),
    ])
}
