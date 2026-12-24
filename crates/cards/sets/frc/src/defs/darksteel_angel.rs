use crate::helpers::*;
use crate::ids::DARKSTEEL_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::object::CounterKind;

// Darksteel Angel: Flying, indestructible
// You can't lose the game and your opponents can't win the game.
// Creatures you control can't have -1/-1 counters put on them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DARKSTEEL_ANGEL, "Darksteel Angel", "{9}", &["Angel"], 4, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying, Keyword::Indestructible])
        .with_ability(Ability::Static(StaticAbility::cant_lose_nor_opponents_win()))
        .with_ability(Ability::Static(StaticAbility::cant_have_counters(
            creatures_you_control(),
            Some(CounterKind::MinusOneMinusOne),
        )))
}
