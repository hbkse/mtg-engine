use crate::ids::ABOMINATION_WORLD_RAVAGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Abomination, World Ravager: Menace, trample
// Mayhem {4}{R} (You may cast this card from your graveyard for {4}{R} if you discarded it this turn. Timing rules still apply.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABOMINATION_WORLD_RAVAGER,
        "Abomination, World Ravager",
        "{7}{R}",
        &["Gamma", "Berserker", "Villain"],
        10,
        10,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace, Keyword::Trample])
    .with_ability(Ability::mayhem("{4}{R}"))
}
