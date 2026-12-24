use crate::helpers::*;
use crate::ids::GILD;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gild: Exile target creature. Create a Gold token. (It's an artifact with "Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GILD, "Gild", "{3}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::create_tokens(token("bng", token_ids::GOLD), 1),
        ]),
    )
}
