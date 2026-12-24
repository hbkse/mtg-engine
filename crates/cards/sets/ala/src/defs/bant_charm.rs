use crate::ids::BANT_CHARM;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bant Charm: Choose one —
// • Destroy target artifact.
// • Put target creature on the bottom of its owner's library.
// • Counter target instant spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BANT_CHARM, "Bant Charm", "{G}{W}{U}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Bottom,
            },
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::spell().with_type(CardType::Instant),
            )],
            Effect::counter(0),
        ),
    ])
}
