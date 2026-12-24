use crate::ids::CATERWAULING_BOGGART;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Caterwauling Boggart: Goblins you control and Elementals you control have menace. (They can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CATERWAULING_BOGGART,
        "Caterwauling Boggart",
        "{3}{R}",
        &["Goblin", "Shaman"],
        2,
        2,
    )
    // One grant to "Goblins and Elementals" (a single menace each).
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .subtype("Goblin")
            .subtype("Elemental")
            .you_control(),
        Keyword::Menace,
    ))
}
