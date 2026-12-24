use crate::helpers::*;
use crate::ids::MAKINDI_STAMPEDE_MAKINDI_MESAS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Makindi Stampede: Creatures you control get +2/+2 until end of turn.
// // Makindi Mesas: This land enters tapped.
// {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        MAKINDI_STAMPEDE_MAKINDI_MESAS,
        "Makindi Stampede",
        "{3}{W}{W}",
    )
    .spell(vec![], pump_team(2, 2))
    .with_modal_back_face(
        CardDefinition::land(MAKINDI_STAMPEDE_MAKINDI_MESAS, "Makindi Mesas")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana(ManaType::White)),
    )
}
