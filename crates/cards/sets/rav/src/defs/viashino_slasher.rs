use crate::helpers::*;
use crate::ids::VIASHINO_SLASHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Viashino Slasher: {R}: This creature gets +1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIASHINO_SLASHER,
        "Viashino Slasher",
        "{1}{R}",
        &["Lizard", "Warrior"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, -1))
            .with_text("{R}: This creature gets +1/-1 until end of turn."),
    )
}
