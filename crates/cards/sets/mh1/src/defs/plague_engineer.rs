use crate::ids::PLAGUE_ENGINEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Plague Engineer: Deathtouch
// As this creature enters, choose a creature type.
// Creatures of the chosen type your opponents control get -1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLAGUE_ENGINEER,
        "Plague Engineer",
        "{2}{B}",
        &["Phyrexian", "Carrier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
    .with_ability(Ability::anthem(
        ObjectFilter::creature().chosen_type().opponent_controls(),
        -1,
        -1,
    ))
}
