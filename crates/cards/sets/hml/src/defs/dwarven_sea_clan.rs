use crate::helpers::ice_age::only_if;
use crate::ids::DWARVEN_SEA_CLAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Dwarven Sea Clan: {T}: Choose target attacking or blocking creature whose controller controls an Island. This creature deals 2 damage to that creature at end of combat. Activate only before the end of combat step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DWARVEN_SEA_CLAN,"Dwarven Sea Clan","{2}{R}",&["Dwarf"],1,1)
.with_ability(only_if(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().in_combat().whose_controller_controls(ObjectFilter::permanent().subtype("Island")))], Effect::delayed(DelayedAt::EndOfCombat, Effect::damage(2, 0))), Condition::Not(Box::new(Condition::DuringStep(Step::EndOfCombat)))).with_text("{T}: Choose target attacking or blocking creature whose controller controls an Island. This creature deals 2 damage to that creature at end of combat. Activate only before the end of combat step."))
}
