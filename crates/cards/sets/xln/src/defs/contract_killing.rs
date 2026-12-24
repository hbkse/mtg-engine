use crate::helpers::*;
use crate::ids::CONTRACT_KILLING;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Contract Killing: Destroy target creature. Create two Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONTRACT_KILLING, "Contract Killing", "{3}{B}{B}").spell(
        vec![mtg_engine_core::target::TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::create_tokens(token("xln", token_ids::TREASURE), 2),
        ]),
    )
}
