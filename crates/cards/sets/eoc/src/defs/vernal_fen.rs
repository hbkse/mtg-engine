use crate::helpers::*;
use crate::ids::VERNAL_FEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Vernal Fen: ({T}: Add {B} or {G}.)
// This land enters tapped unless you control two or more basic lands.
pub fn card() -> CardDefinition {
    CardDefinition::land(VERNAL_FEN, "Vernal Fen")
        .with_subtypes(&["Swamp", "Forest"])
        .with_ability(enters_tapped_unless(control_at_least(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .supertype(Supertype::Basic),
            2,
        )))
}
