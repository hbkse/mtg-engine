use crate::ids::AETHERTOW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aethertow: Put target attacking or blocking creature on top of its owner's library.
// Conspire (As you cast this spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose a new target for the copy.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(AETHERTOW, "Aethertow", "{3}{W/U}")
        .with_ability(Ability::conspire())
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        )
}
