use crate::helpers::*;
use crate::ids::WILD_AESTHIR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wild Aesthir: Flying, first strike
// {W}{W}: This creature gets +2/+0 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WILD_AESTHIR,"Wild Aesthir","{2}{W}",&["Bird"],1,1)
.with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
.with_ability(Ability::activated_once_per_turn(vec![mana("{W}{W}")], vec![], Effect::pump_self(2, 0)).with_text("{W}{W}: This creature gets +2/+0 until end of turn. Activate only once each turn."))
}
