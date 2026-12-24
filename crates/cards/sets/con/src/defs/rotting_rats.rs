use crate::helpers::*;
use crate::ids::ROTTING_RATS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Rotting Rats: When this creature enters, each player discards a card.
// Unearth {1}{B} ({1}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROTTING_RATS,
        "Rotting Rats",
        "{1}{B}",
        &["Zombie", "Rat"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(discard_for(1, PlayerRef::EachPlayer))
            .with_text("When this creature enters, each player discards a card."),
    )
    .with_ability(Ability::unearth("{1}{B}"))
}
