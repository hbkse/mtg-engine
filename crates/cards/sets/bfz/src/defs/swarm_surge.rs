use crate::helpers::*;
use crate::ids::SWARM_SURGE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Swarm Surge: Devoid (This card has no color.)
// Creatures you control get +2/+0 until end of turn. Colorless creatures you control also gain first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SWARM_SURGE, "Swarm Surge", "{2}{B}")
        .devoid()
        .spell(
            vec![],
            Effect::seq(vec![
                pump_team(2, 0),
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control().colorless()),
                    Keyword::FirstStrike,
                ),
            ]),
        )
}
