use crate::ids::HILL_GIGAS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Hill Gigas: Trample, haste
// Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HILL_GIGAS, "Hill Gigas", "{4}{R}{R}", &["Giant"], 5, 4)
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
        .with_ability(Ability::typecycling("Mountain", "{2}"))
}
