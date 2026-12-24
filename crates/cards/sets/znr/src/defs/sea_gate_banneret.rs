use crate::helpers::*;
use crate::ids::SEA_GATE_BANNERET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Sea Gate Banneret: {4}{W}: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEA_GATE_BANNERET,
        "Sea Gate Banneret",
        "{W}",
        &["Kor", "Warrior"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{4}{W}")], vec![], pump_team(1, 1))
            .with_text("{4}{W}: Creatures you control get +1/+1 until end of turn."),
    )
}
