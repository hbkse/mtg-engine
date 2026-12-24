use crate::ids::GLORIOUS_DECAY;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Glorious Decay: Choose one —
// • Destroy target artifact.
// • Glorious Decay deals 4 damage to target creature with flying.
// • Exile target card from a graveyard. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GLORIOUS_DECAY, "Glorious Decay", "{1}{G}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Flying),
            )],
            Effect::damage(4, 0),
        ),
        (
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::seq(vec![Effect::exile(Objects::Target(0)), Effect::draw(1)]),
        ),
    ])
}
