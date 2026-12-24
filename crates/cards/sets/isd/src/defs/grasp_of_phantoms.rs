use crate::ids::GRASP_OF_PHANTOMS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Grasp of Phantoms: Put target creature on top of its owner's library.
// Flashback {7}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRASP_OF_PHANTOMS, "Grasp of Phantoms", "{3}{U}")
        .with_ability(Ability::flashback("{7}{U}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        )
}
