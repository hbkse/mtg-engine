use crate::helpers::*;
use crate::ids::NULLTREAD_GARGANTUAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Nulltread Gargantuan: When this creature enters, put a creature you control on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NULLTREAD_GARGANTUAN,
        "Nulltread Gargantuan",
        "{1}{G}{U}",
        &["Beast"],
        5,
        6,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                .named("chosen"),
            Effect::PutIntoLibrary {
                what: Objects::named("chosen"),
                position: LibraryPosition::Top,
            },
        ]))
        .with_text(
            "When this creature enters, put a creature you control on top of its owner's library.",
        ),
    )
}
