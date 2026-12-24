use crate::ids::DAWNHART_DISCIPLE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Dawnhart Disciple: Whenever another Human you control enters, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAWNHART_DISCIPLE, "Dawnhart Disciple", "{1}{G}", &["Human", "Warlock"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().subtype("Human").other()),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever another Human you control enters, this creature gets +1/+1 until end of turn."),
    )
}
