use crate::helpers::*;
use crate::ids::BEVERLY_CRUSHER_SHIPS_DOCTOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::target::TargetSpec;

// Beverly Crusher, Ship's Doctor: Seek out — Whenever you draw your second card each turn, put a +1/+1 counter on each of up to three target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEVERLY_CRUSHER_SHIPS_DOCTOR,
        "Beverly Crusher, Ship's Doctor",
        "{2}{W}",
        &["Human", "Doctor"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
            plus_one_counter_on(Objects::EachTarget),
        )
        .with_text("Seek out — Whenever you draw your second card each turn, put a +1/+1 counter on each of up to three target creatures."),
    )
}
