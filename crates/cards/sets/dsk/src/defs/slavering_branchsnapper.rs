use crate::ids::SLAVERING_BRANCHSNAPPER;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;

// Slavering Branchsnapper: Trample
// Forestcycling {2} ({2}, Discard this card: Search your library for a Forest card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLAVERING_BRANCHSNAPPER,
        "Slavering Branchsnapper",
        "{4}{G}{G}",
        &["Lizard"],
        7,
        6,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::typecycling("Forest", "{2}"))
}
