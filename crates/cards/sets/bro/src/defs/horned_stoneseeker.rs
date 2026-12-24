use crate::helpers::*;
use crate::ids::HORNED_STONESEEKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Horned Stoneseeker: Menace
// When this creature enters, create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// When this creature leaves the battlefield, sacrifice a Powerstone.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HORNED_STONESEEKER,
        "Horned Stoneseeker",
        "{1}{R}",
        &["Lizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_enters(create_powerstones(1)).with_text(
            "When this creature enters, create a tapped Powerstone token. (It's an artifact with \"{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.\")",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent().subtype("Powerstone"),
                count: Amount::Fixed(1),
            },
        )
        .with_text("When this creature leaves the battlefield, sacrifice a Powerstone."),
    )
}
