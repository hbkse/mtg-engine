use crate::ids::FLEETFEATHER_COCKATRICE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Fleetfeather Cockatrice: Flash
// Flying, deathtouch
// {5}{G}{U}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLEETFEATHER_COCKATRICE,
        "Fleetfeather Cockatrice",
        "{3}{G}{U}",
        &["Cockatrice"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying, Keyword::Deathtouch])
    .with_ability(Ability::monstrosity(3, "{5}{G}{U}"))
}
