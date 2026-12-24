use crate::ids::DAGGERMAW_MEGALODON;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;

// Daggermaw Megalodon: Vigilance
// Islandcycling {2} ({2}, Discard this card: Search your library for an Island card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAGGERMAW_MEGALODON,
        "Daggermaw Megalodon",
        "{4}{U}{U}",
        &["Shark"],
        5,
        7,
    )
    .with_keywords(&[Vigilance])
    .with_ability(Ability::typecycling("Island", "{2}"))
}
