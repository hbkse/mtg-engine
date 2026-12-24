use crate::helpers::*;
use crate::ids::RIVETEERS_REQUISITIONER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Riveteers Requisitioner: When this creature dies, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Blitz {2}{R} (If you cast this spell for its blitz cost, it gains haste and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIVETEERS_REQUISITIONER,
        "Riveteers Requisitioner",
        "{1}{R}",
        &["Lizard", "Rogue"],
        3,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(token("snc", token_ids::TREASURE), 1))
            .with_text("When this creature dies, create a Treasure token."),
    )
    .blitz("{2}{R}")
}
