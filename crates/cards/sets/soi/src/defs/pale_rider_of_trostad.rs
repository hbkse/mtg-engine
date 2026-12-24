use crate::helpers::*;
use crate::ids::PALE_RIDER_OF_TROSTAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Pale Rider of Trostad: Skulk (This creature can't be blocked by creatures with greater power.)
// When this creature enters, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PALE_RIDER_OF_TROSTAD,
        "Pale Rider of Trostad",
        "{1}{B}",
        &["Spirit"],
        3,
        3,
    )
    .with_ability(Ability::skulk())
    .with_ability(
        Ability::when_enters(discard(1)).with_text("When this creature enters, discard a card."),
    )
}
