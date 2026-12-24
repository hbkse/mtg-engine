use crate::helpers::*;
use crate::ids::SHALAI_AND_HALLAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Shalai and Hallar: Flying, vigilance
// Whenever one or more +1/+1 counters are put on a creature you control, Shalai and Hallar deals that much damage to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHALAI_AND_HALLAR,
        "Shalai and Hallar",
        "{1}{R}{G}{W}",
        &["Angel", "Elf"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::counters_put(
                creatures_you_control(),
                CounterKind::PlusOnePlusOne,
                Who::Any,
            ),
            vec![TargetSpec::opponent()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever one or more +1/+1 counters are put on a creature you control, Shalai and Hallar deals that much damage to target opponent."),
    )
}
