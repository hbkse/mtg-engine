use crate::helpers::*;
use crate::ids::SEKKUAR_DEATHKEEPER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Sek'Kuar, Deathkeeper: Whenever another nontoken creature you control dies, create a 3/1 black and red Graveborn creature token with haste.
pub fn card() -> CardDefinition {
    // No Scryfall token for it: defined inline.
    let graveborn = CardDefinition::creature_token(
        "Graveborn",
        &[Color::Black, Color::Red],
        &["Graveborn"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Haste]);
    CardDefinition::creature(
        SEKKUAR_DEATHKEEPER,
        "Sek'Kuar, Deathkeeper",
        "{2}{B}{R}{G}",
        &["Orc", "Shaman"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other().token(false)),
            vec![],
            Effect::create_tokens(graveborn, 1),
        )
        .with_text("Whenever another nontoken creature you control dies, create a 3/1 black and red Graveborn creature token with haste."),
    )
}
