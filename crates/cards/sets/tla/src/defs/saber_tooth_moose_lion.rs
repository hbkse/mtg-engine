use crate::ids::SABER_TOOTH_MOOSE_LION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Saber-Tooth Moose-Lion: Reach
// Forestcycling {2} ({2}, Discard this card: Search your library for a Forest card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SABER_TOOTH_MOOSE_LION,
        "Saber-Tooth Moose-Lion",
        "{4}{G}{G}",
        &["Elk", "Cat"],
        7,
        7,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::typecycling("Forest", "{2}"))
}
