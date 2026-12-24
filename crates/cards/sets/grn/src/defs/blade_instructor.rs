use crate::ids::BLADE_INSTRUCTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Blade Instructor: Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLADE_INSTRUCTOR,
        "Blade Instructor",
        "{2}{W}",
        &["Human", "Soldier"],
        3,
        1,
    )
    .with_ability(Ability::mentor())
}
