use crate::helpers::*;
use crate::ids::GILT_LEAF_SEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Gilt-Leaf Seer: {G}, {T}: Look at the top two cards of your library, then put them back in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GILT_LEAF_SEER,
        "Gilt-Leaf Seer",
        "{2}{G}",
        &["Elf", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![],
            Effect::PutIntoLibrary {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(2)),
                },
                position: LibraryPosition::TopInAnyOrder,
            },
        )
        .with_text(
            "{G}, {T}: Look at the top two cards of your library, then put them back in any order.",
        ),
    )
}
