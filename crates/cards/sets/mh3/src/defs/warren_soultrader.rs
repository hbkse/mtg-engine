use crate::helpers::*;
use crate::ids::WARREN_SOULTRADER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Warren Soultrader: Pay 1 life, Sacrifice another creature: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARREN_SOULTRADER,
        "Warren Soultrader",
        "{2}{B}",
        &["Zombie", "Goblin", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::PayLife(1),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::create_tokens(token("mh3", token_ids::TREASURE), 1),
        )
        .with_text("Pay 1 life, Sacrifice another creature: Create a Treasure token."),
    )
}
