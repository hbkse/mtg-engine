use crate::helpers::*;
use crate::ids::AVEN_SMOKEWEAVER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Aven Smokeweaver: Flying, protection from red
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_SMOKEWEAVER,
        "Aven Smokeweaver",
        "{2}{U}{U}",
        &["Bird", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(protection_from(Color::Red))
}
