use crate::helpers::*;
use crate::ids::FAMILY_REUNION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Family Reunion: Choose one —
// • Creatures you control get +1/+1 until end of turn.
// • Creatures you control gain hexproof until end of turn. (They can't be the targets of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FAMILY_REUNION, "Family Reunion", "{1}{W}").modal(vec![
        (vec![], pump_team(1, 1)),
        (
            vec![],
            // Rule 611.2c: only the creatures you control as it resolves.
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::Hexproof,
            ),
        ),
    ])
}
