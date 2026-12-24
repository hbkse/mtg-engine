use crate::helpers::*;
use crate::ids::BATTERSHIELD_WARRIOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Battershield Warrior: Boast — {1}{W}: Creatures you control get +1/+1 until end of turn. (Activate only if this creature attacked this turn and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTERSHIELD_WARRIOR,
        "Battershield Warrior",
        "{2}{W}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::boast(vec![mana("{1}{W}")], vec![], pump_team(1, 1))
            .with_text("Boast — {1}{W}: Creatures you control get +1/+1 until end of turn."),
    )
}
