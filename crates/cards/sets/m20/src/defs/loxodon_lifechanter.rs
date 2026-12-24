use crate::helpers::*;
use crate::ids::LOXODON_LIFECHANTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Loxodon Lifechanter: When this creature enters, you may have your life total become the total toughness of creatures you control.
// {5}{W}: This creature gets +X/+X until end of turn, where X is your life total.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOXODON_LIFECHANTER,
        "Loxodon Lifechanter",
        "{5}{W}",
        &["Elephant", "Cleric"],
        4,
        6,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            // Rule 119.5: the player gains or loses the difference.
            effect: Box::new(Effect::SetLifeTotal {
                player: PlayerRef::Controller,
                amount: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::TotalToughness,
                },
            }),
        })
        .with_text("When this creature enters, you may have your life total become the total toughness of creatures you control."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{W}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::LifeOf(PlayerRef::Controller),
                toughness: Amount::LifeOf(PlayerRef::Controller),
            },
        )
        .with_text("{5}{W}: This creature gets +X/+X until end of turn, where X is your life total."),
    )
}
