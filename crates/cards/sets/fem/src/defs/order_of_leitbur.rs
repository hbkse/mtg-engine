use crate::helpers::*;
use crate::ids::ORDER_OF_LEITBUR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Order of Leitbur: Protection from black
// {W}: This creature gains first strike until end of turn.
// {W}{W}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORDER_OF_LEITBUR,
        "Order of Leitbur",
        "{W}{W}",
        &["Human", "Cleric", "Knight"],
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
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("{W}: This creature gains first strike until end of turn."),
    )
    .with_ability(
        Ability::activated(vec![mana("{W}{W}")], vec![], Effect::pump_self(1, 0))
            .with_text("{W}{W}: This creature gets +1/+0 until end of turn."),
    )
}
