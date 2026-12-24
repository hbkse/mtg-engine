use crate::helpers::*;
use crate::ids::STILLMOON_CAVALIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Stillmoon Cavalier: Protection from white and from black
// {W/B}: This creature gains flying until end of turn.
// {W/B}: This creature gains first strike until end of turn.
// {W/B}{W/B}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STILLMOON_CAVALIER,
        "Stillmoon Cavalier",
        "{1}{W/B}{W/B}",
        &["Zombie", "Knight"],
        2,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any)
            .color(Color::White)
            .color(Color::Black),
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{W/B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{W/B}: This creature gains flying until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W/B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("{W/B}: This creature gains first strike until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W/B}{W/B}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{W/B}{W/B}: This creature gets +1/+0 until end of turn."),
    )
}
