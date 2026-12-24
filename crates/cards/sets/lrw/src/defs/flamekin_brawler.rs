use crate::helpers::*;
use crate::ids::FLAMEKIN_BRAWLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Flamekin Brawler: {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMEKIN_BRAWLER,
        "Flamekin Brawler",
        "{R}",
        &["Elemental", "Warrior"],
        0,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
