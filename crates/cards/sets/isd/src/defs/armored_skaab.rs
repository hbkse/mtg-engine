use crate::ids::ARMORED_SKAAB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Armored Skaab: When this creature enters, mill four cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMORED_SKAAB,
        "Armored Skaab",
        "{2}{U}",
        &["Zombie", "Warrior"],
        1,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(4),
        })
        .with_text("When this creature enters, mill four cards."),
    )
}
