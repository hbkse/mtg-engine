use crate::helpers::*;
use crate::ids::QALA_AJANIS_PRIDEMATE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Qala, Ajani's Pridemate: Whenever Qala attacks, other attacking creatures you control get +X/+0 until end of turn, where X is the number of counters on Qala.
// Whenever you gain life, put a +1/+1 counter on Qala.
// {3}{W}: You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QALA_AJANIS_PRIDEMATE,
        "Qala, Ajani's Pridemate",
        "{3}{W}",
        &["Cat", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control().attacking().other()),
                power: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::TotalCounters,
                },
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever Qala attacks, other attacking creatures you control get +X/+0 until end of turn, where X is the number of counters on Qala."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on Qala."),
    )
    .with_ability(
        Ability::activated(vec![mana("{3}{W}")], vec![], Effect::gain_life(1))
            .with_text("{3}{W}: You gain 1 life."),
    )
}
