use crate::ids::GLUTTONOUS_CYCLOPS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Gluttonous Cyclops: {5}{R}{R}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLUTTONOUS_CYCLOPS,
        "Gluttonous Cyclops",
        "{5}{R}",
        &["Cyclops"],
        5,
        4,
    )
    .with_ability(Ability::monstrosity(3, "{5}{R}{R}"))
}
