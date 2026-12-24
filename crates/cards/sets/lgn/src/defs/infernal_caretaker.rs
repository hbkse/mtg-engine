use crate::helpers::*;
use crate::ids::INFERNAL_CARETAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Infernal Caretaker: Morph {3}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, return all Zombie cards from all graveyards to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INFERNAL_CARETAKER,
        "Infernal Caretaker",
        "{3}{B}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(Ability::morph("{3}{B}"))
    .with_ability(when_turned_face_up(
        vec![],
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::card_in_graveyard().subtype("Zombie"),
        )),
        "When this creature is turned face up, return all Zombie cards from all graveyards to their owners' hands.",
    ))
}
