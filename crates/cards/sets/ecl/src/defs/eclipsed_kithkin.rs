use crate::helpers::eclipsed_look;
use crate::ids::ECLIPSED_KITHKIN;
use mtg_engine_core::card::CardDefinition;

// Eclipsed Kithkin: When this creature enters, look at the top four cards of your library. You may reveal a Kithkin, Forest, or Plains card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ECLIPSED_KITHKIN,
        "Eclipsed Kithkin",
        "{G/W}{G/W}",
        &["Kithkin", "Scout"],
        2,
        1,
    )
    .with_ability(eclipsed_look(["Kithkin", "Forest", "Plains"]))
}
