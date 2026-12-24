use crate::helpers::*;
use crate::ids::FLESHTAKER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Fleshtaker: Whenever you sacrifice another creature, you gain 1 life and scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// {1}, Sacrifice another creature: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLESHTAKER,
        "Fleshtaker",
        "{W}{B}",
        &["Human", "Assassin"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(creatures_you_control().other()),
            vec![],
            Effect::seq(vec![Effect::gain_life(1), Effect::scry(1)]),
        )
        .with_text("Whenever you sacrifice another creature, you gain 1 life and scry 1."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        )
        .with_text("{1}, Sacrifice another creature: This creature gets +2/+2 until end of turn."),
    )
}
