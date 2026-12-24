use crate::helpers::*;
use crate::ids::JEONG_JEONG_THE_DESERTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Jeong Jeong, the Deserter: Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)
// Exhaust — {3}: Put a +1/+1 counter on Jeong Jeong. When you next cast a Lesson spell this turn, copy it and you may choose new targets for the copy. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JEONG_JEONG_THE_DESERTER,
        "Jeong Jeong, the Deserter",
        "{2}{R}",
        &["Human", "Rebel", "Ally"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::firebending(1))
    .with_ability(
        Ability::exhaust(
            vec![mana("{3}")],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::delayed(
                    DelayedAt::YouNextCast(ObjectFilter::spell().subtype("Lesson")),
                    Effect::copy_spell(Objects::Triggering),
                ),
            ]),
            false,
        )
        .with_text("Exhaust — {3}: Put a +1/+1 counter on Jeong Jeong. When you next cast a Lesson spell this turn, copy it and you may choose new targets for the copy."),
    )
}
