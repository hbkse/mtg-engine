use crate::ids::MARKOV_WALTZER;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Haste},
    Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Markov Waltzer: Flying, haste
// At the beginning of combat on your turn, up to two target creatures you control each get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARKOV_WALTZER,
        "Markov Waltzer",
        "{2}{R}{W}",
        &["Vampire"],
        1,
        3,
    )
    .with_keywords(&[Flying, Haste])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control().up_to(Amount::Fixed(2))],
            Effect::Pump {
                what: Objects::EachTarget,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("At the beginning of combat on your turn, up to two target creatures you control each get +1/+0 until end of turn."),
    )
}
