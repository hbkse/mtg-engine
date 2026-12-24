use crate::helpers::*;
use crate::ids::THE_THIRTEENTH_DOCTOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Thirteenth Doctor: Paradox — Whenever you cast a spell from anywhere other than your hand, put a +1/+1 counter on target creature.
// Team TARDIS — At the beginning of your end step, untap each creature you control with a counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_THIRTEENTH_DOCTOR, "The Thirteenth Doctor", "{1}{G}{U}", &["Time Lord", "Doctor"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().not_cast_from_hand()),
                vec![TargetSpec::creature()],
                plus_counter(0),
            )
            .with_text("Paradox — Whenever you cast a spell from anywhere other than your hand, put a +1/+1 counter on target creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::Untap(Objects::Matching(creatures_you_control().with_any_counter())),
            )
            .with_text("Team TARDIS — At the beginning of your end step, untap each creature you control with a counter on it."),
        )
}
