use crate::ids::FEASTER_OF_FOOLS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Feaster of Fools: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Flying
// Devour 2 (As this creature enters, you may sacrifice any number of creatures. It enters with twice that many +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEASTER_OF_FOOLS,
        "Feaster of Fools",
        "{4}{B}{B}",
        &["Demon"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Convoke, Keyword::Flying])
    .with_ability(Ability::devour(2))
}
