use crate::ids::DARK_REVENANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dark Revenant: Flying
// When this creature dies, put it on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DARK_REVENANT, "Dark Revenant", "{3}{B}", &["Spirit"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_dies(Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Top,
            })
            .with_text("When this creature dies, put it on top of its owner's library."),
        )
}
