use crate::ids::HERALD_OF_ETERNAL_DAWN;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Herald of Eternal Dawn: Flash. Flying. You can't lose the game and your opponents can't win the game.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERALD_OF_ETERNAL_DAWN,
        "Herald of Eternal Dawn",
        "{4}{W}{W}{W}",
        &["Angel"],
        6,
        6,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(Ability::Static(StaticAbility::cant_lose_nor_opponents_win()))
}
