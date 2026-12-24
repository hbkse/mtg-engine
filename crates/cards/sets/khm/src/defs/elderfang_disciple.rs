use crate::helpers::*;
use crate::ids::ELDERFANG_DISCIPLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Elderfang Disciple: When this creature enters, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELDERFANG_DISCIPLE,
        "Elderfang Disciple",
        "{1}{B}",
        &["Elf", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(discard_for(1, PlayerRef::EachOpponent))
            .with_text("When this creature enters, each opponent discards a card."),
    )
}
