use crate::helpers::*;
use crate::ids::SAVVY_PROFITEER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Savvy Profiteer: {T}: Add {R}.
// {3}, {T}: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAVVY_PROFITEER,
        "Savvy Profiteer",
        "{1}{R}",
        &["Ferengi", "Rogue"],
        2,
        1,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Red))
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![],
            Effect::create_tokens(token("trk", token_ids::TREASURE), 1),
        )
        .with_text("{3}, {T}: Create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
    )
}
