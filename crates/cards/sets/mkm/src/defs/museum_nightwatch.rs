use crate::helpers::create_detective;
use crate::ids::MUSEUM_NIGHTWATCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Museum Nightwatch: When this creature dies, create a 2/2 white and blue Detective creature token.
// Disguise {1}{W} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUSEUM_NIGHTWATCH,
        "Museum Nightwatch",
        "{3}{W}",
        &["Centaur", "Soldier"],
        3,
        2,
    )
    .with_ability(Ability::when_dies(create_detective(1)).with_text(
        "When this creature dies, create a 2/2 white and blue Detective creature token.",
    ))
    .with_ability(Ability::disguise("{1}{W}"))
}
