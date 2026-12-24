use crate::ids::AMAZING_SPIDER_GIRL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Amazing Spider-Girl: Web-slinging {2}{W} (You may cast this spell for {2}{W} if you also return a tapped creature you control to its owner's hand.)
// Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMAZING_SPIDER_GIRL,
        "Amazing Spider-Girl",
        "{3}{W}{W}",
        &["Spider", "Human", "Hero"],
        5,
        4,
    )
    .legendary()
    .with_ability(Ability::web_slinging("{2}{W}"))
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
}
