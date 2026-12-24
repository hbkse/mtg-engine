use crate::ids::SANDBAR_MERFOLK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Sandbar Merfolk: Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANDBAR_MERFOLK,
        "Sandbar Merfolk",
        "{U}",
        &["Merfolk"],
        1,
        1,
    )
    .with_ability(Ability::cycling("{2}"))
}
