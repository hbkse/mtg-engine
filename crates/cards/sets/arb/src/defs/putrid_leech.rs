use crate::ids::PUTRID_LEECH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Putrid Leech: Pay 2 life: This creature gets +2/+2 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PUTRID_LEECH,
        "Putrid Leech",
        "{B}{G}",
        &["Zombie", "Leech"],
        2,
        2,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            ..ActivatedAbility::new(vec![Cost::PayLife(2)], vec![], Effect::pump_self(2, 2))
        })
        .with_text(
            "Pay 2 life: This creature gets +2/+2 until end of turn. Activate only once each turn.",
        ),
    )
}
