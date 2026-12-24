use crate::ids::ILL_TEMPERED_CYCLOPS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Ill-Tempered Cyclops: Trample
// {5}{R}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ILL_TEMPERED_CYCLOPS,
        "Ill-Tempered Cyclops",
        "{3}{R}",
        &["Cyclops"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::monstrosity(3, "{5}{R}"))
}
