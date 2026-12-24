use crate::ids::HARMONIC_CONVERGENCE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Harmonic Convergence: Put all enchantments on top of their owners' libraries.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HARMONIC_CONVERGENCE, "Harmonic Convergence", "{2}{G}").spell(
        vec![],
        Effect::PutIntoLibrary {
            what: Objects::Matching(ObjectFilter::permanent().with_type(CardType::Enchantment)),
            position: LibraryPosition::Top,
        },
    )
}
