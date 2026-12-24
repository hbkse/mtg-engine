use crate::helpers::*;
use crate::ids::SIBSIG_ICEBREAKERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sibsig Icebreakers: When this creature enters, each player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIBSIG_ICEBREAKERS,
        "Sibsig Icebreakers",
        "{2}{B}",
        &["Zombie"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(discard_for(1, PlayerRef::EachPlayer))
            .with_text("When this creature enters, each player discards a card."),
    )
}
