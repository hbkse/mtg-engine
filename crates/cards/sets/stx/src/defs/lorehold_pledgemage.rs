use crate::helpers::*;
use crate::ids::LOREHOLD_PLEDGEMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Lorehold Pledgemage: First strike
// Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOREHOLD_PLEDGEMAGE,
        "Lorehold Pledgemage",
        "{1}{R/W}{R/W}",
        &["Kor", "Shaman"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(magecraft(), vec![], Effect::pump_self(1, 0)).with_text(
            "Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature gets +1/+0 until end of turn.",
        ),
    )
}
