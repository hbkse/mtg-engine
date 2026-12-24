use crate::helpers::*;
use crate::ids::OVERWHELM;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;

// Overwhelm: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Creatures you control get +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OVERWHELM, "Overwhelm", "{5}{G}{G}")
        .with_keywords(&[Convoke])
        .spell(vec![], pump_team(3, 3))
}
