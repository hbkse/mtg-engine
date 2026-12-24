use crate::helpers::*;
use crate::ids::CHILLING_TRAP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chilling Trap: Target creature gets -4/-0 until end of turn. If you control a Wizard, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHILLING_TRAP, "Chilling Trap", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, -4, 0),
            Effect::when(
                you_control_one(ObjectFilter::permanent().subtype("Wizard")),
                Effect::draw(1),
            ),
        ]),
    )
}
