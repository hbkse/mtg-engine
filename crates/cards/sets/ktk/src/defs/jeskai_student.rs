use crate::ids::JESKAI_STUDENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Jeskai Student: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JESKAI_STUDENT,
        "Jeskai Student",
        "{1}{W}",
        &["Human", "Monk"],
        1,
        3,
    )
    .with_ability(Ability::prowess())
}
