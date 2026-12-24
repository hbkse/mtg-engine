use crate::ids::VILE_ENTOMBER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Vile Entomber: Deathtouch. When this creature enters, search your library for a card, put that card into your graveyard, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VILE_ENTOMBER,
        "Vile Entomber",
        "{2}{B}{B}",
        &["Zombie", "Warlock"],
        2,
        2,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(Ability::when_enters(Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Graveyard)).with_text("When this creature enters, search your library for a card, put that card into your graveyard, then shuffle."))
}
