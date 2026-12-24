use crate::ids::THOUSAND_WINDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thousand Winds: Flying
// Morph {5}{U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, return all other tapped creatures to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THOUSAND_WINDS, "Thousand Winds", "{4}{U}{U}", &["Elemental"], 5, 6)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::morph("{5}{U}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![],
            Effect::ReturnToHand(Objects::Matching(ObjectFilter::creature().tapped(true).other())),
        )
        .with_text("When this creature is turned face up, return all other tapped creatures to their owners' hands."),
    )
}
