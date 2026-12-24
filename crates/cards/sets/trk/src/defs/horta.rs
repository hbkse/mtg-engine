use crate::ids::HORTA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Horta: Trample
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HORTA, "Horta", "{4}{R}{R}", &["Elemental"], 7, 6)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::typecycling("Basic land", "{2}"))
}
