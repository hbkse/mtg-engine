use crate::ids::SPIDER_MAN_WEB_SLINGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Spider-Man, Web-Slinger: Web-slinging {W} (You may cast this spell for {W} if you also return a tapped creature you control to its owner's hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_MAN_WEB_SLINGER,
        "Spider-Man, Web-Slinger",
        "{2}{W}",
        &["Spider", "Human", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::web_slinging("{W}"))
}
