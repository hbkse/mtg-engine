use crate::helpers::*;
use crate::ids::BAKE_INTO_A_PIE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bake into a Pie: Destroy target creature. Create a Food token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BAKE_INTO_A_PIE, "Bake into a Pie", "{2}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::create_tokens(token("fdn", token_ids::FOOD), 1),
        ]),
    )
}
