use crate::helpers::*;
use crate::ids::WARHORN_BLAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Warhorn Blast: Creatures you control get +2/+1 until end of turn.
// Foretell {2}{W} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(WARHORN_BLAST, "Warhorn Blast", "{4}{W}")
        .with_ability(Ability::foretell("{2}{W}"))
        .spell(vec![], pump_team(2, 1))
}
