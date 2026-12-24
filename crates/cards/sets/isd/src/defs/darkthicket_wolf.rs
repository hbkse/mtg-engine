use crate::helpers::*;
use crate::ids::DARKTHICKET_WOLF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Darkthicket Wolf: {2}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARKTHICKET_WOLF,
        "Darkthicket Wolf",
        "{1}{G}",
        &["Wolf"],
        2,
        2,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            ..ActivatedAbility::new(vec![mana("{2}{G}")], vec![], Effect::pump_self(2, 2))
        })
        .with_text(
            "{2}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.",
        ),
    )
}
