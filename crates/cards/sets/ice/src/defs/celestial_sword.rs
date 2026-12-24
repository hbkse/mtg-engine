use crate::helpers::*;
use crate::ids::CELESTIAL_SWORD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Celestial Sword: {3}, {T}: Target creature you control gets +3/+3 until end of turn. Its controller sacrifices it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CELESTIAL_SWORD,"Celestial Sword","{6}")
.with_ability(Ability::activated(vec![mana("{3}"), Cost::Tap], vec![TargetSpec::creature().you_control()], Effect::seq(vec![Effect::pump(Objects::Target(0), 3, 3), at_next_end_step(Effect::its_controller_sacrifices(Objects::Target(0)))])).with_text("{3}, {T}: Target creature you control gets +3/+3 until end of turn. Its controller sacrifices it at the beginning of the next end step."))
}
