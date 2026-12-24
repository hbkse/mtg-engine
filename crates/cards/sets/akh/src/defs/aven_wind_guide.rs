use crate::ids::AVEN_WIND_GUIDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Aven Wind Guide: Flying, vigilance
// Creature tokens you control have flying and vigilance.
// Embalm {4}{W}{U} ({4}{W}{U}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Bird Warrior with no mana cost. Embalm only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_WIND_GUIDE,
        "Aven Wind Guide",
        "{2}{W}{U}",
        &["Bird", "Warrior"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(Ability::grant(
        ObjectFilter::creature().token(true).you_control(),
        Keyword::Flying,
    ))
    .with_ability(Ability::grant(
        ObjectFilter::creature().token(true).you_control(),
        Keyword::Vigilance,
    ))
    .with_ability(Ability::embalm("{4}{W}{U}"))
}
