use crate::ids::UNRAVEL_THE_AETHER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Unravel the Aether: Choose target artifact or enchantment. Its owner shuffles it into their library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNRAVEL_THE_AETHER, "Unravel the Aether", "{1}{G}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().with(
            Predicate::Type(vec![CardType::Artifact, CardType::Enchantment]),
        ))],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Shuffled,
        },
    )
}
