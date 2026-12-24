use crate::helpers::*;
use crate::ids::TYVAR_THE_PUMMELER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Indestructible};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};

// Tyvar, the Pummeler: Tap another untapped creature you control: Tyvar gains indestructible until end of turn. Tap it.
// {3}{G}{G}: Creatures you control get +X/+X until end of turn, where X is the greatest power among creatures you control.
pub fn card() -> CardDefinition {
    let x = || Amount::Aggregate {
        over: Objects::Matching(creatures_you_control()),
        what: Aggregate::GreatestPower,
    };
    CardDefinition::creature(
        TYVAR_THE_PUMMELER,
        "Tyvar, the Pummeler",
        "{1}{G}{G}",
        &["Elf", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(creatures_you_control().other().tapped(false), 1)],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Indestructible),
                Effect::Tap(Objects::This),
            ]),
        )
        .with_text("Tap another untapped creature you control: Tyvar gains indestructible until end of turn. Tap it."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}{G}")],
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: x(),
                toughness: x(),
            },
        )
        .with_text("{3}{G}{G}: Creatures you control get +X/+X until end of turn, where X is the greatest power among creatures you control."),
    )
}
