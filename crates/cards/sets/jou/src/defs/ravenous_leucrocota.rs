use crate::ids::RAVENOUS_LEUCROCOTA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Ravenous Leucrocota: Vigilance
// {6}{G}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENOUS_LEUCROCOTA,
        "Ravenous Leucrocota",
        "{3}{G}",
        &["Beast"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::monstrosity(3, "{6}{G}"))
}
