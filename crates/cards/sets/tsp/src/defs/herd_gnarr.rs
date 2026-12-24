use crate::ids::HERD_GNARR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Herd Gnarr: Whenever another creature you control enters, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HERD_GNARR, "Herd Gnarr", "{3}{G}", &["Beast"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().you_control().other()),
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Whenever another creature you control enters, this creature gets +2/+2 until end of turn."),
    )
}
