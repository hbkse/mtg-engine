use crate::ids::SANDBAR_SERPENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Sandbar Serpent: Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANDBAR_SERPENT,
        "Sandbar Serpent",
        "{4}{U}",
        &["Serpent"],
        3,
        4,
    )
    .with_ability(Ability::cycling("{2}"))
}
