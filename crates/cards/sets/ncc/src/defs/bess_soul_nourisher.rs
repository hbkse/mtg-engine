use crate::helpers::*;
use crate::ids::BESS_SOUL_NOURISHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::object::CounterKind;

// Bess, Soul Nourisher: Whenever one or more other creatures you control with base power and toughness 1/1 enter, put a +1/+1 counter on Bess.
// Whenever Bess attacks, each other creature you control with base power and toughness 1/1 gets +X/+X until end of turn, where X is the number of +1/+1 counters on Bess.
pub fn card() -> CardDefinition {
    let ones = || creatures_you_control().other().base_power_toughness(1, 1);
    let x = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::creature(BESS_SOUL_NOURISHER, "Bess, Soul Nourisher", "{1}{G}{W}", &["Human", "Citizen"], 1, 1)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(EventFilter::enters(ones())),
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text("Whenever one or more other creatures you control with base power and toughness 1/1 enter, put a +1/+1 counter on Bess."),
        )
        .with_ability(
            Ability::when_attacks(Effect::Pump { what: Objects::Matching(ones()), power: x(), toughness: x() })
                .with_text("Whenever Bess attacks, each other creature you control with base power and toughness 1/1 gets +X/+X until end of turn, where X is the number of +1/+1 counters on Bess."),
        )
}
