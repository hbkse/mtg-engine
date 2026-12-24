use crate::helpers::ice_age::when_it_leaves_this_turn;
use crate::helpers::*;
use crate::ids::PHANTASMAL_MOUNT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Phantasmal Mount: Flying
// {T}: Target creature you control with toughness 2 or less gets +1/+1 and gains flying until end of turn. When this creature leaves the battlefield this turn, sacrifice that creature. When the creature leaves the battlefield this turn, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PHANTASMAL_MOUNT,"Phantasmal Mount","{1}{U}",&["Illusion","Horse"],1,1)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().max_toughness(2).you_control())], Effect::seq(vec![pump_and_grant(Objects::Target(0), 1, 1, Keyword::Flying), when_it_leaves_this_turn(Objects::This, Effect::sacrifice(Objects::Target(0))), when_it_leaves_this_turn(Objects::Target(0), Effect::sacrifice(Objects::This))])).with_text("{T}: Target creature you control with toughness 2 or less gets +1/+1 and gains flying until end of turn. When this creature leaves the battlefield this turn, sacrifice that creature. When the creature leaves the battlefield this turn, sacrifice this creature."))
}
