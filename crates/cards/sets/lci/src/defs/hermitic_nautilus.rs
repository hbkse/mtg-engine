use crate::helpers::*;
use crate::ids::HERMITIC_NAUTILUS;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Hermitic Nautilus: Vigilance
// {1}{U}: This creature gets +3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERMITIC_NAUTILUS,
        "Hermitic Nautilus",
        "{1}{U}",
        &["Nautilus"],
        1,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::activated(vec![mana("{1}{U}")], vec![], Effect::pump_self(3, -3))
            .with_text("{1}{U}: This creature gets +3/-3 until end of turn."),
    )
}
