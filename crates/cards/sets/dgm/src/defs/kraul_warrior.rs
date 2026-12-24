use crate::helpers::*;
use crate::ids::KRAUL_WARRIOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kraul Warrior: {5}{G}: This creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRAUL_WARRIOR,
        "Kraul Warrior",
        "{1}{G}",
        &["Insect", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{5}{G}")], vec![], Effect::pump_self(3, 3))
            .with_text("{5}{G}: This creature gets +3/+3 until end of turn."),
    )
}
