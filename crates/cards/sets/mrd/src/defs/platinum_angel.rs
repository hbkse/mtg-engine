use crate::ids::PLATINUM_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};

// Platinum Angel: Flying
// You can't lose the game and your opponents can't win the game.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PLATINUM_ANGEL, "Platinum Angel", "{7}", &["Angel"], 4, 4)
        .also_type(Artifact)
        .with_keywords(&[Flying])
        .with_ability(Ability::Static(StaticAbility::cant_lose_nor_opponents_win()))
}
