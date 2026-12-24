use crate::helpers::*;
use crate::ids::BREAK_OF_DAY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Break of Day: Creatures you control get +1/+1 until end of turn.
// Fateful hour — If you have 5 or less life, those creatures gain indestructible until end of turn. (Damage and effects that say "destroy" don't destroy them.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BREAK_OF_DAY, "Break of Day", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            pump_team(1, 1),
            Effect::when(
                fateful_hour(),
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Indestructible,
                ),
            ),
        ]),
    )
}
