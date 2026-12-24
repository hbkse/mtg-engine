use crate::helpers::eclipsed_look;
use crate::ids::ECLIPSED_MERROW;
use mtg_engine_core::card::CardDefinition;

// Eclipsed Merrow: When this creature enters, look at the top four cards of your library. You may reveal a Merfolk, Plains, or Island card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ECLIPSED_MERROW,
        "Eclipsed Merrow",
        "{W/U}{W/U}{W/U}",
        &["Merfolk", "Scout"],
        2,
        3,
    )
    .with_ability(eclipsed_look(["Merfolk", "Plains", "Island"]))
}
