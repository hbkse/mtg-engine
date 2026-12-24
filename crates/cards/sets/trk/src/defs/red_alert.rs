use crate::helpers::*;
use crate::ids::RED_ALERT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Red Alert!: This spell costs {2} less to cast if a creature is attacking you.
// Creatures you control get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RED_ALERT, "Red Alert!", "{2}{R}")
        // Rules 118.7a, 508.1b: attacking you, not a planeswalker you control.
        .with_ability(Ability::CostsLessBy(Amount::IfElse {
            condition: Box::new(one_exists(
                ObjectFilter::creature().attacking_player(ControllerFilter::You),
            )),
            then: Box::new(Amount::Fixed(2)),
            otherwise: Box::new(Amount::Fixed(0)),
        }))
        .spell(vec![], pump_all(creatures_you_control(), Amount::Fixed(2)))
}
