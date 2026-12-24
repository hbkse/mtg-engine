use crate::helpers::ice_age::{activated_fewer_times_than, only_if};
use crate::helpers::*;
use crate::ids::ROTEROTHOPTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};

// Roterothopter: Flying
// {2}: This creature gets +1/+0 until end of turn. Activate no more than twice each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROTEROTHOPTER,"Roterothopter","{1}",&["Thopter"],0,2).also_type(CardType::Artifact)
.with_keywords(&[Keyword::Flying])
.with_ability(only_if(Ability::activated(vec![mana("{2}")], vec![], Effect::pump_self(1, 0)), activated_fewer_times_than(Amount::Fixed(2))).with_text("{2}: This creature gets +1/+0 until end of turn. Activate no more than twice each turn."))
}
