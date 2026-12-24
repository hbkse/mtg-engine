use crate::helpers::*;
use crate::ids::WOLFS_QUARRY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wolf's Quarry: Create three 1/1 green Boar creature tokens with "When this token dies, create a Food token."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WOLFS_QUARRY, "Wolf's Quarry", "{4}{G}{G}").spell(
        vec![],
        Effect::create_tokens(token("eld", token_ids::BOAR_1_1_GREEN), 3),
    )
}
