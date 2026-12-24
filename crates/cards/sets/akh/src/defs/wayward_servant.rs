use crate::helpers::*;
use crate::ids::WAYWARD_SERVANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Wayward Servant: Whenever another Zombie you control enters, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WAYWARD_SERVANT, "Wayward Servant", "{W}{B}", &["Zombie"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Zombie").you_control().other()),
            vec![],
            drain(1),
        )
        .with_text("Whenever another Zombie you control enters, each opponent loses 1 life and you gain 1 life."),
    )
}
