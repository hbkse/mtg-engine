use crate::helpers::*;
use crate::ids::WOLF_SKULL_SHAMAN;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wolf-Skull Shaman: Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, create a 2/2 green Wolf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOLF_SKULL_SHAMAN,
        "Wolf-Skull Shaman",
        "{1}{G}",
        &["Elf", "Shaman"],
        2,
        2,
    )
    .with_ability(kinship(
        Effect::create_tokens(token("mor", token_ids::WOLF_2_2_GREEN), 1),
        "Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, create a 2/2 green Wolf creature token.",
    ))
}
