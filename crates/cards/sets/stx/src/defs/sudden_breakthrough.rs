use crate::helpers::*;
use crate::ids::SUDDEN_BREAKTHROUGH;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sudden Breakthrough: Target creature gets +2/+0 and gains first strike until end of turn.
// Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUDDEN_BREAKTHROUGH, "Sudden Breakthrough", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 0),
            Effect::gain_keyword(Objects::Target(0), FirstStrike),
            Effect::create_tokens(token("stx", token_ids::TREASURE), 1),
        ]),
    )
}
