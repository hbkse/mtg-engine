use crate::helpers::*;
use crate::ids::MOUNTAIN_TITAN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Mountain Titan: {1}{R}{R}: Until end of turn, whenever you cast a black spell, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOUNTAIN_TITAN,"Mountain Titan","{2}{B}{R}",&["Giant"],2,2)
.with_ability(Ability::activated(vec![mana("{1}{R}{R}")], vec![], Effect::delayed(DelayedAt::WheneverThisTurn(Box::new(Trigger::casts(Who::You, ObjectFilter::spell().color(Color::Black)))), plus_one(Objects::This, 1))).with_text("{1}{R}{R}: Until end of turn, whenever you cast a black spell, put a +1/+1 counter on this creature."))
}
