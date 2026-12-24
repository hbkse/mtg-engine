use crate::helpers::*;
use crate::ids::MURDEROUS_RIDER_SWIFT_END;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Murderous Rider: Lifelink
// When this creature dies, put it on the bottom of its owner's library.
// // Swift End: Destroy target creature or planeswalker. You lose 2 life. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MURDEROUS_RIDER_SWIFT_END,
        "Murderous Rider",
        "{1}{B}{B}",
        &["Zombie", "Knight"],
        2,
        3,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::when_dies(Effect::PutIntoLibrary {
            what: Objects::This,
            position: LibraryPosition::Bottom,
        })
        .with_text("When this creature dies, put it on the bottom of its owner's library."),
    )
    .with_adventure(
        CardDefinition::instant(MURDEROUS_RIDER_SWIFT_END, "Swift End", "{1}{B}{B}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::creature_or_planeswalker()],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    lose(2, PlayerRef::Controller),
                ]),
            ),
    )
}
