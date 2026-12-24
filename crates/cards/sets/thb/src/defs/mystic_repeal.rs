use crate::ids::MYSTIC_REPEAL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mystic Repeal: Put target enchantment on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MYSTIC_REPEAL, "Mystic Repeal", "{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        )],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Bottom,
        },
    )
}
