use crate::ids::HUMPBACK_WHALES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Humpback Whales: Vigilance, ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUMPBACK_WHALES,
        "Humpback Whales",
        "{4}{U}{U}",
        &["Whale"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::typecycling("Basic land", "{2}"))
}
