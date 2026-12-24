use crate::ids::DWARVEN_FORGE_CHANTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Dwarven Forge-Chanter: Ward—Pay 2 life.
// Prowess
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWARVEN_FORGE_CHANTER,
        "Dwarven Forge-Chanter",
        "{1}{R}",
        &["Dwarf", "Wizard"],
        1,
        3,
    )
    .with_ability(Ability::ward("", 2))
    .with_ability(Ability::prowess())
}
