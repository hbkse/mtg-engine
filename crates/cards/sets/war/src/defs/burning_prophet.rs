use crate::helpers::*;
use crate::ids::BURNING_PROPHET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Burning Prophet: Whenever you cast a noncreature spell, this creature gets +1/+0 until end of turn, then scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BURNING_PROPHET, "Burning Prophet", "{1}{R}", &["Human", "Wizard"], 1, 3).with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::seq(vec![Effect::pump_self(1, 0), Effect::scry(1)]),
        )
        .with_text("Whenever you cast a noncreature spell, this creature gets +1/+0 until end of turn, then scry 1."),
    )
}
