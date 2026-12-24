use crate::helpers::*;
use crate::ids::AMBITIOUS_ASSAULT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ambitious Assault: Creatures you control get +2/+0 until end of turn. If you control a modified creature, draw a card. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(AMBITIOUS_ASSAULT, "Ambitious Assault", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            pump_team(2, 0),
            // Rule 700.9: modified.
            Effect::when(
                control_at_least(creatures_you_control().modified(true), 1),
                Effect::draw(1),
            ),
        ]),
    )
}
