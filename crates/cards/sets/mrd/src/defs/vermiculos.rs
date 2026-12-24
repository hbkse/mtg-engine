use crate::helpers::*;
use crate::ids::VERMICULOS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Vermiculos: Whenever an artifact enters, this creature gets +4/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VERMICULOS, "Vermiculos", "{4}{B}", &["Horror"], 1, 1).with_ability(
        Ability::triggered(Trigger::enters(artifact()), vec![], Effect::pump_self(4, 4))
            .with_text("Whenever an artifact enters, this creature gets +4/+4 until end of turn."),
    )
}
