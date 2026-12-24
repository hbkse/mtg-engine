use crate::ids::GOBLIN_GRAPPLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Goblin Grappler: Provoke (Whenever this creature attacks, you may have target creature defending player controls untap and block it if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_GRAPPLER, "Goblin Grappler", "{R}", &["Goblin"], 1, 1)
        .with_ability(Ability::provoke())
}
