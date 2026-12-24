use crate::helpers::*;
use crate::ids::WOODLAND_ACOLYTE_MEND_THE_WILDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Woodland Acolyte: When this creature enters, draw a card.
// // Mend the Wilds: Put target permanent card from your graveyard on top of your library. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOODLAND_ACOLYTE_MEND_THE_WILDS,
        "Woodland Acolyte",
        "{2}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
    .with_adventure(
        CardDefinition::instant(WOODLAND_ACOLYTE_MEND_THE_WILDS, "Mend the Wilds", "{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(
                    permanent_card(FilterZone::Graveyard).you_own(),
                )],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                },
            ),
    )
}
