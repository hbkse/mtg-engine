use crate::helpers::*;
use crate::ids::WHITE_SHIELD_CRUSADER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// White Shield Crusader: Protection from black
// {W}: This creature gains flying until end of turn.
// {W}{W}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHITE_SHIELD_CRUSADER,
        "White Shield Crusader",
        "{W}{W}",
        &["Human", "Knight"],
        2,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{W}: This creature gains flying until end of turn."),
    )
    .with_ability(
        Ability::activated(vec![mana("{W}{W}")], vec![], Effect::pump_self(1, 0))
            .with_text("{W}{W}: This creature gets +1/+0 until end of turn."),
    )
}
