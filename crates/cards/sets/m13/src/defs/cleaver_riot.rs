use crate::helpers::*;
use crate::ids::CLEAVER_RIOT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Cleaver Riot: Creatures you control gain double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CLEAVER_RIOT, "Cleaver Riot", "{4}{R}").spell(
        vec![],
        Effect::gain_keyword(
            Objects::Matching(creatures_you_control()),
            Keyword::DoubleStrike,
        ),
    )
}
