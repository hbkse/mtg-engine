use crate::helpers::*;
use crate::ids::NAMELESS_ONE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Nameless One: Nameless One's power and toughness are each equal to the number of Wizards on the battlefield.
// Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NAMELESS_ONE,
        "Nameless One",
        "{3}{U}",
        &["Wizard", "Avatar"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(power_and_toughness_equal(number_of("Wizard")))
    .with_ability(Ability::morph("{2}{U}"))
}
