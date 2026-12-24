use crate::helpers::*;
use crate::ids::CHAMELEON_COLOSSUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Chameleon Colossus: Changeling (This card is every creature type.)
// Protection from black
// {2}{G}{G}: This creature gets +X/+X until end of turn, where X is its power.
pub fn card() -> CardDefinition {
    let power = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        CHAMELEON_COLOSSUS,
        "Chameleon Colossus",
        "{2}{G}{G}",
        &["Shapeshifter"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Changeling])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}{G}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: power(),
                toughness: power(),
            },
        )
        .with_text("{2}{G}{G}: This creature gets +X/+X until end of turn, where X is its power."),
    )
}
