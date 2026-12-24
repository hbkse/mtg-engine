use crate::helpers::*;
use crate::ids::THRAN_QUARRY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::turn::Step;

// Thran Quarry: At the beginning of the end step, if you control no creatures, sacrifice this land.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(THRAN_QUARRY, "Thran Quarry")
.with_ability(Ability::triggered_if(Trigger::step_begins(Step::End, Who::Any), Condition::Not(Box::new(one_exists(creatures_you_control()))), vec![], Effect::sacrifice(Objects::This)).with_text("At the beginning of the end step, if you control no creatures, sacrifice this land."))
.with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
