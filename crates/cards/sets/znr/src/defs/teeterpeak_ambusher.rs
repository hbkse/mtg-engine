use crate::helpers::*;
use crate::ids::TEETERPEAK_AMBUSHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Teeterpeak Ambusher: {2}{R}: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEETERPEAK_AMBUSHER,
        "Teeterpeak Ambusher",
        "{1}{R}",
        &["Goblin", "Warrior"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{R}")], vec![], Effect::pump_self(2, 0))
            .with_text("{2}{R}: This creature gets +2/+0 until end of turn."),
    )
}
