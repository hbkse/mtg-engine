use crate::ids::HERITAGE_RECLAMATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Heritage Reclamation: Choose one —
// • Destroy target artifact.
// • Destroy target enchantment.
// • Exile up to one target card from a graveyard. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HERITAGE_RECLAMATION, "Heritage Reclamation", "{1}{G}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
            Effect::seq(vec![Effect::exile(Objects::Target(0)), Effect::draw(1)]),
        ),
    ])
}
