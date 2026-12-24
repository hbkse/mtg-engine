use crate::ids::ABYSSAL_PERSECUTOR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Abyssal Persecutor: Flying, trample
// You can't win the game and your opponents can't lose the game.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABYSSAL_PERSECUTOR,
        "Abyssal Persecutor",
        "{2}{B}{B}",
        &["Demon"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    // Rules 104.2b / 104.3e.
    .with_ability(Ability::Static(StaticAbility::cant_win(Who::You)))
    .with_ability(Ability::Static(StaticAbility::cant_lose(Who::Opponent)))
}
