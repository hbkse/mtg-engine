use crate::helpers::*;
use crate::ids::THE_DOCTOR_EMH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// The Doctor, EMH: When The Doctor enters, put a +1/+1 counter on target creature. Then put a +1/+1 counter on each creature you control with a counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_DOCTOR_EMH,
        "The Doctor, EMH",
        "{3}{G/W}{G/W}",
        &["Illusion", "Doctor"],
        3,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                plus_counter(0),
                // "Then": the target now has a counter.
                plus_one_counter(Objects::Matching(
                    creatures_you_control().with_any_counter(),
                )),
            ]),
        )
        .with_text("When The Doctor enters, put a +1/+1 counter on target creature. Then put a +1/+1 counter on each creature you control with a counter on it."),
    )
}
