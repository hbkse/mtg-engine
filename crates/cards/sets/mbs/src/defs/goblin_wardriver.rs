use crate::ids::GOBLIN_WARDRIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Goblin Wardriver: Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_WARDRIVER,
        "Goblin Wardriver",
        "{R}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::battle_cry())
}
