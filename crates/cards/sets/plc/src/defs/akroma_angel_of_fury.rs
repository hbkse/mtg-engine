use crate::helpers::*;
use crate::ids::AKROMA_ANGEL_OF_FURY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Akroma, Angel of Fury: This spell can't be countered.
// Flying, trample, protection from white and from blue
// {R}: Akroma gets +1/+0 until end of turn.
// Morph {3}{R}{R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn her face up any time for her morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKROMA_ANGEL_OF_FURY,
        "Akroma, Angel of Fury",
        "{5}{R}{R}{R}",
        &["Angel"],
        6,
        6,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue),
    ))
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: Akroma gets +1/+0 until end of turn."),
    )
    .with_ability(Ability::morph("{3}{R}{R}{R}"))
}
