use crate::helpers::*;
use crate::ids::DINA_ESSENCE_BREWER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Dina, Essence Brewer: Whenever you sacrifice a creature, draw a card. This ability triggers only once each turn.
// {2}, {T}, Sacrifice another creature: You gain X life and put X +1/+1 counters on target creature you control, where X is the sacrificed creature's power.
pub fn card() -> CardDefinition {
    // Rules 608.2h / 107.1b: its power as it last existed, at least zero.
    let x = || {
        Amount::at_least_zero(Amount::Quantity {
            of: Objects::PermanentsPaidForCost,
            what: Quantity::Power,
        })
    };
    CardDefinition::creature(
        DINA_ESSENCE_BREWER,
        "Dina, Essence Brewer",
        "{1}{B}{G}",
        &["Dryad", "Druid"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::sacrificed(creatures_you_control()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you sacrifice a creature, draw a card. This ability triggers only once each turn."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::Tap,
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: x(),
                },
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: x(),
                },
            ]),
        )
        .with_text("{2}, {T}, Sacrifice another creature: You gain X life and put X +1/+1 counters on target creature you control, where X is the sacrificed creature's power."),
    )
}
