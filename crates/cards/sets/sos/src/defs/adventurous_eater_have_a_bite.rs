use crate::ids::ADVENTUROUS_EATER_HAVE_A_BITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Adventurous Eater: This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Have a Bite: Put a +1/+1 counter on target creature. You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADVENTUROUS_EATER_HAVE_A_BITE,
        "Adventurous Eater",
        "{2}{B}",
        &["Human", "Warlock"],
        3,
        2,
    )
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::sorcery(ADVENTUROUS_EATER_HAVE_A_BITE, "Have a Bite", "{B}").spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
                Effect::gain_life(1),
            ]),
        ),
    )
}
