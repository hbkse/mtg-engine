use crate::ids::BANISHMENT_DECREE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Banishment Decree: Put target artifact, creature, or enchantment on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BANISHMENT_DECREE, "Banishment Decree", "{3}{W}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
            CardType::Artifact,
            CardType::Creature,
            CardType::Enchantment,
        ]))],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Top,
        },
    )
}
