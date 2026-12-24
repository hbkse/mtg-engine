use crate::ids::UPROOT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Land;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Uproot: Put target land on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UPROOT, "Uproot", "{3}{G}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Land),
            )],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        )
}
