use crate::helpers::ice_age::snow;
use crate::helpers::*;
use crate::ids::GOBLIN_SKI_PATROL;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Goblin Ski Patrol: {1}{R}: This creature gets +2/+0 and gains flying. Its controller sacrifices it at the beginning of the next end step. Activate only once and only if you control a snow Mountain.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_SKI_PATROL,"Goblin Ski Patrol","{1}{R}",&["Goblin"],1,1)
.with_ability(Ability::Activated(ActivatedAbility { once_ever: true, condition: Some(you_control_one(snow("Mountain"))), ..ActivatedAbility::new(vec![mana("{1}{R}")], vec![], Effect::seq(vec![pump_and_grant(Objects::This, 2, 0, Keyword::Flying), at_next_end_step(Effect::its_controller_sacrifices(Objects::This))])) }).with_text("{1}{R}: This creature gets +2/+0 and gains flying. Its controller sacrifices it at the beginning of the next end step. Activate only once and only if you control a snow Mountain."))
}
