use crate::helpers::*;
use crate::ids::EVERNIGHT_SHADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Evernight Shade: {B}: This creature gets +1/+1 until end of turn.
// Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EVERNIGHT_SHADE,
        "Evernight Shade",
        "{3}{B}",
        &["Shade"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{B}: This creature gets +1/+1 until end of turn."),
    )
    .with_ability(Ability::undying())
}
