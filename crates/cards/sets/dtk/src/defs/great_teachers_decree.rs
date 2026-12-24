use crate::helpers::*;
use crate::ids::GREAT_TEACHERS_DECREE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Great Teacher's Decree: Creatures you control get +2/+1 until end of turn.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GREAT_TEACHERS_DECREE, "Great Teacher's Decree", "{3}{W}")
        .with_keywords(&[Keyword::Rebound])
        .spell(vec![], pump_team(2, 1))
}
