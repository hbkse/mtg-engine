use crate::ids::ROGUE_KAVU;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Rogue Kavu: Whenever this creature attacks alone, it gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROGUE_KAVU, "Rogue Kavu", "{1}{R}", &["Kavu"], 1, 1).with_ability(
        Ability::triggered(
            Trigger::attacks_alone(ObjectFilter::attached_self()),
            vec![],
            Effect::pump_self(2, 0),
        )
        .with_text("Whenever this creature attacks alone, it gets +2/+0 until end of turn."),
    )
}
