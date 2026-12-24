use crate::helpers::*;
use crate::ids::TANAZIR_QUANDRIX;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Tanazir Quandrix: Flying, trample
// When Tanazir Quandrix enters, double the number of +1/+1 counters on target creature you control.
// Whenever Tanazir Quandrix attacks, you may have the base power and toughness of other creatures you control become equal to Tanazir Quandrix's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    let tanazirs = |what: Quantity| Amount::Quantity {
        of: Objects::This,
        what,
    };
    CardDefinition::creature(
        TANAZIR_QUANDRIX,
        "Tanazir Quandrix",
        "{3}{G}{U}",
        &["Elder", "Dragon"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::DoubleCounters {
                on: Objects::Target(0),
                counter: Some(CounterKind::PlusOnePlusOne),
            },
        )
        .with_text("When Tanazir Quandrix enters, double the number of +1/+1 counters on target creature you control."),
    )
    .with_ability(
        Ability::when_attacks(Effect::Optional {
            effect: Box::new(Effect::set_base_power_toughness(
                Objects::Matching(creatures_you_control().other()),
                tanazirs(Quantity::Power),
                tanazirs(Quantity::Toughness),
                true,
            )),
        })
        .with_text("Whenever Tanazir Quandrix attacks, you may have the base power and toughness of other creatures you control become equal to Tanazir Quandrix's power and toughness until end of turn."),
    )
}
