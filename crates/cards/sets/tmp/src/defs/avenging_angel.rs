use crate::ids::AVENGING_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};

// Avenging Angel: Flying
// When this creature dies, you may put it on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVENGING_ANGEL,
        "Avenging Angel",
        "{3}{W}{W}",
        &["Angel"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::PutIntoLibrary {
                    what: Objects::This,
                    position: LibraryPosition::Top,
                }),
            },
        )
        .with_text("When this creature dies, you may put it on top of its owner's library."),
    )
}
