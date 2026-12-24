use crate::ids::GLUTTONOUS_SLIME;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Gluttonous Slime: Flash
// Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with that many +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLUTTONOUS_SLIME,
        "Gluttonous Slime",
        "{2}{G}",
        &["Ooze"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::devour(1))
}
