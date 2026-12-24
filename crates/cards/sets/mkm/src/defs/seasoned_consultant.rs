use crate::ids::SEASONED_CONSULTANT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Seasoned Consultant: Whenever you attack with three or more creatures, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEASONED_CONSULTANT, "Seasoned Consultant", "{1}{W}", &["Human", "Detective"], 1, 3)
        .with_ability(
            Ability::triggered(Trigger::attack(Who::You, 3), vec![], Effect::pump_self(2, 0))
                .with_text("Whenever you attack with three or more creatures, this creature gets +2/+0 until end of turn."),
        )
}
