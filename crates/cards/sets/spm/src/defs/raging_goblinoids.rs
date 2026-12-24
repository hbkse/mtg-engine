use crate::ids::RAGING_GOBLINOIDS;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;

// Raging Goblinoids: Haste
// Mayhem {2}{R} (You may cast this card from your graveyard for {2}{R} if you discarded it this turn. Timing rules still apply.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAGING_GOBLINOIDS,
        "Raging Goblinoids",
        "{4}{R}",
        &["Goblin", "Berserker", "Villain"],
        5,
        4,
    )
    .with_keywords(&[Haste])
    .with_ability(Ability::mayhem("{2}{R}"))
}
