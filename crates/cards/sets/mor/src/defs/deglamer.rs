use crate::ids::DEGLAMER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deglamer: Choose target artifact or enchantment. Its owner shuffles it into their library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEGLAMER, "Deglamer", "{1}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .with_type(CardType::Enchantment),
        )],
        // Rule 701.24a: it goes into its owner's library, which is shuffled.
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Shuffled,
        },
    )
}
