use crate::helpers::ice_age::{activated_fewer_times_than, only_if};
use crate::helpers::*;
use crate::ids::SOUL_KISS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Soul Kiss: Enchant creature
// {B}, Pay 1 life: Enchanted creature gets +2/+2 until end of turn. Activate no more than three times each turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SOUL_KISS,"Soul Kiss","{2}{B}",ObjectFilter::creature())
.with_ability(only_if(Ability::activated(vec![mana("{B}"), Cost::PayLife(1)], vec![], Effect::pump(Objects::Attached, 2, 2)), activated_fewer_times_than(Amount::Fixed(3))).with_text("{B}, Pay 1 life: Enchanted creature gets +2/+2 until end of turn. Activate no more than three times each turn."))
}
