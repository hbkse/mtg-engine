use crate::helpers::eclipsed_look;
use crate::ids::ECLIPSED_FLAMEKIN;
use mtg_engine_core::card::CardDefinition;

// Eclipsed Flamekin: When this creature enters, look at the top four cards of your library. You may reveal an Elemental, Island, or Mountain card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ECLIPSED_FLAMEKIN,
        "Eclipsed Flamekin",
        "{1}{U/R}{U/R}",
        &["Elemental", "Scout"],
        1,
        4,
    )
    .with_ability(eclipsed_look(["Elemental", "Island", "Mountain"]))
}
