use crate::helpers::*;
use crate::ids::MOCKINGBIRD_BOBBI_MORSE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Mockingbird, Bobbi Morse: Whenever Mockingbird is dealt damage, put a +1/+1 counter on her. (She must survive the damage to get the counter.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOCKINGBIRD_BOBBI_MORSE,
        "Mockingbird, Bobbi Morse",
        "{3}{W}",
        &["Human", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever Mockingbird is dealt damage, put a +1/+1 counter on her."),
    )
}
