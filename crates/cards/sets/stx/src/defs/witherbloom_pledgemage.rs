use crate::helpers::*;
use crate::ids::WITHERBLOOM_PLEDGEMAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Witherbloom Pledgemage: Magecraft — Whenever you cast or copy an instant or sorcery spell, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WITHERBLOOM_PLEDGEMAGE,
        "Witherbloom Pledgemage",
        "{3}{B/G}{B/G}",
        &["Treefolk", "Warlock"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(magecraft(), vec![], Effect::gain_life(1)).with_text(
            "Magecraft — Whenever you cast or copy an instant or sorcery spell, you gain 1 life.",
        ),
    )
}
