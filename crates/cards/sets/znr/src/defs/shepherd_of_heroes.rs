use crate::helpers::*;
use crate::ids::SHEPHERD_OF_HEROES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Shepherd of Heroes: Flying
// When this creature enters, you gain 2 life for each creature in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHEPHERD_OF_HEROES,
        "Shepherd of Heroes",
        "{4}{W}",
        &["Angel", "Cleric"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Scaled(Box::new(party_size()), 2),
        })
        .with_text("When this creature enters, you gain 2 life for each creature in your party."),
    )
}
