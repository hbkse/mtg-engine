use crate::helpers::eclipsed_look;
use crate::ids::ECLIPSED_ELF;
use mtg_engine_core::card::CardDefinition;

// Eclipsed Elf: When this creature enters, look at the top four cards of your library. You may reveal an Elf, Swamp, or Forest card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ECLIPSED_ELF,
        "Eclipsed Elf",
        "{B/G}{B/G}{B/G}",
        &["Elf", "Scout"],
        3,
        2,
    )
    .with_ability(eclipsed_look(["Elf", "Swamp", "Forest"]))
}
