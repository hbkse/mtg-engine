use crate::helpers::*;
use crate::ids::SPIDER_MAN_BROOKLYN_VISIONARY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Spider-Man, Brooklyn Visionary: Web-slinging {2}{G} (You may cast this spell for {2}{G} if you also return a tapped creature you control to its owner's hand.)
// When Spider-Man enters, search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_MAN_BROOKLYN_VISIONARY,
        "Spider-Man, Brooklyn Visionary",
        "{4}{G}",
        &["Spider", "Human", "Hero"],
        4,
        3,
    )
    .legendary()
    .with_ability(Ability::web_slinging("{2}{G}"))
    .with_ability(
        Ability::when_enters(search_basic_lands(1, CardDestination::BattlefieldTapped))
            .with_text("When Spider-Man enters, search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
