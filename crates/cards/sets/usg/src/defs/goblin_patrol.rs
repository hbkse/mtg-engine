use crate::ids::GOBLIN_PATROL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Goblin Patrol: Echo {R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_PATROL, "Goblin Patrol", "{R}", &["Goblin"], 2, 1)
        .with_ability(Ability::echo("{R}"))
}
