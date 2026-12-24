use crate::helpers::eclipsed_look;
use crate::ids::ECLIPSED_BOGGART;
use mtg_engine_core::card::CardDefinition;

// Eclipsed Boggart: When this creature enters, look at the top four cards of your library. You may reveal a Goblin, Swamp, or Mountain card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ECLIPSED_BOGGART,
        "Eclipsed Boggart",
        "{B/R}{B/R}{B/R}",
        &["Goblin", "Scout"],
        2,
        3,
    )
    .with_ability(eclipsed_look(["Goblin", "Swamp", "Mountain"]))
}
