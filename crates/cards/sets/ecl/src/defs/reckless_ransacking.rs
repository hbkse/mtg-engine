use crate::helpers::*;
use crate::ids::RECKLESS_RANSACKING;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Reckless Ransacking: Target creature gets +3/+2 until end of turn. Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(RECKLESS_RANSACKING, "Reckless Ransacking", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 2),
            Effect::create_tokens(token("ecl", token_ids::TREASURE), 1),
        ]),
    )
}
