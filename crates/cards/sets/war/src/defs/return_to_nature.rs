use crate::ids::RETURN_TO_NATURE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Return to Nature: Choose one —
// • Destroy target artifact.
// • Destroy target enchantment.
// • Exile target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RETURN_TO_NATURE, "Return to Nature", "{1}{G}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::exile(Objects::Target(0)),
        ),
    ])
}
