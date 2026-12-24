use crate::helpers::*;
use crate::ids::DINA_SOUL_STEEPER;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Dina, Soul Steeper: Whenever you gain life, each opponent loses 1 life.
// {1}, Sacrifice another creature: Dina gets +X/+0 until end of turn, where X is the sacrificed creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DINA_SOUL_STEEPER,
        "Dina, Soul Steeper",
        "{B}{G}",
        &["Dryad", "Druid"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            lose(1, PlayerRef::EachOpponent),
        )
        .with_text("Whenever you gain life, each opponent loses 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeMatching(creatures_you_control().other())],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalPowerAsLastExisted,
                },
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{1}, Sacrifice another creature: Dina gets +X/+0 until end of turn, where X is the sacrificed creature's power."),
    )
}
