use crate::helpers::*;
use crate::ids::GREMLIN_TAMER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Gremlin Tamer: Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, create a 1/1 red Gremlin creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREMLIN_TAMER,
        "Gremlin Tamer",
        "{W}{U}",
        &["Human", "Scout"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            eerie(),
            vec![],
            Effect::create_tokens(token("dsk", token_ids::GREMLIN_1_1_RED), 1),
        )
        .with_text("Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, create a 1/1 red Gremlin creature token."),
    )
}
