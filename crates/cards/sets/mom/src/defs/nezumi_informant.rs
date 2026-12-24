use crate::helpers::*;
use crate::ids::NEZUMI_INFORMANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Nezumi Informant: When this creature enters, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEZUMI_INFORMANT,
        "Nezumi Informant",
        "{1}{B}",
        &["Rat", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(discard_for(1, PlayerRef::EachOpponent))
            .with_text("When this creature enters, each opponent discards a card."),
    )
}
