use crate::ids::EXCAVATION_MOLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Excavation Mole: Trample
// When this creature enters, mill three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXCAVATION_MOLE,
        "Excavation Mole",
        "{2}{G}",
        &["Mole"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(3),
        })
        .with_text("When this creature enters, mill three cards."),
    )
}
