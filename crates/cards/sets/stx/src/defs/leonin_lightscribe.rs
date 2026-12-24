use crate::helpers::*;
use crate::ids::LEONIN_LIGHTSCRIBE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Leonin Lightscribe: Magecraft — Whenever you cast or copy an instant or sorcery spell, creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONIN_LIGHTSCRIBE,
        "Leonin Lightscribe",
        "{1}{W}",
        &["Cat", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            magecraft(),
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, creatures you control get +1/+1 until end of turn."),
    )
}
