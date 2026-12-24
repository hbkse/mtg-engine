use crate::helpers::*;
use crate::ids::VAULT_ROBBER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Vault Robber: {1}, {T}, Exile a creature card from your graveyard: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAULT_ROBBER,
        "Vault Robber",
        "{1}{R}",
        &["Dwarf", "Rogue"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::Tap,
                Cost::ExileMatching(creature_card_in_your_graveyard()),
            ],
            vec![],
            Effect::create_tokens(token("khm", token_ids::TREASURE), 1),
        )
        .with_text("{1}, {T}, Exile a creature card from your graveyard: Create a Treasure token."),
    )
}
