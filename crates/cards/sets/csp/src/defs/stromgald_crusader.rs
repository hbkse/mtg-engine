use crate::helpers::*;
use crate::ids::STROMGALD_CRUSADER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Stromgald Crusader: Protection from white
// {B}: This creature gains flying until end of turn.
// {B}{B}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STROMGALD_CRUSADER,
        "Stromgald Crusader",
        "{B}{B}",
        &["Zombie", "Knight"],
        2,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{B}: This creature gains flying until end of turn."),
    )
    .with_ability(
        Ability::activated(vec![mana("{B}{B}")], vec![], Effect::pump_self(1, 0))
            .with_text("{B}{B}: This creature gets +1/+0 until end of turn."),
    )
}
