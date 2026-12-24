use crate::ids::MUMMY_PARAMOUNT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mummy Paramount: Whenever another Zombie you control enters, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MUMMY_PARAMOUNT, "Mummy Paramount", "{1}{W}", &["Zombie"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Zombie").you_control().other()),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever another Zombie you control enters, this creature gets +1/+1 until end of turn."),
    )
}
