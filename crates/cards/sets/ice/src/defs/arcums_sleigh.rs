use crate::helpers::ice_age::{only_if, snow_land};
use crate::helpers::*;
use crate::ids::ARCUMS_SLEIGH;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Arcum's Sleigh: {2}, {T}: Target creature gains vigilance until end of turn. Activate only during combat and only if defending player controls a snow land.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ARCUMS_SLEIGH,"Arcum's Sleigh","{1}")
.with_ability(only_if(Ability::activated(vec![mana("{2}"), Cost::Tap], vec![TargetSpec::creature()], Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance)), Condition::All(vec![Condition::DuringCombat { before_blockers: false }, one_exists(snow_land().controlled_by(ControllerFilter::DefendingPlayer))])).with_text("{2}, {T}: Target creature gains vigilance until end of turn. Activate only during combat and only if defending player controls a snow land."))
}
