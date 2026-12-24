use crate::ids::RIFTBURST_HELLION;
use mtg_engine_core::ability::{Ability, Keyword::Reach};
use mtg_engine_core::card::CardDefinition;

// Riftburst Hellion: Reach
// Disguise {4}{R/G}{R/G} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIFTBURST_HELLION,
        "Riftburst Hellion",
        "{5}{R}{G}",
        &["Hellion"],
        6,
        7,
    )
    .with_keywords(&[Reach])
    .with_ability(Ability::disguise("{4}{R/G}{R/G}"))
}
