use crate::helpers::*;
use crate::ids::LOOT_THE_ANOMALY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Loot, the Anomaly: If Loot's power is negative, he assigns combat damage as though his power were positive. Threshold — Sacrifice another creature or planeswalker: Loot gets -2/-0 until end of turn. Activate only if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOOT_THE_ANOMALY,
        "Loot, the Anomaly",
        "{2}{B}",
        &["Beast", "Horror"],
        -2,
        4,
    )
    .legendary()
    // Rule 510.1a.
    .with_ability(Ability::Static(
        StaticAbility::AssignsCombatDamageAsThoughPowerPositive,
    ))
    .with_ability({
        let Ability::Activated(a) = Ability::activated(
            vec![Cost::SacrificeMatching(
                creature_or_planeswalker().you_control().other(),
            )],
            vec![],
            Effect::pump_self(-2, 0),
        ) else {
            unreachable!()
        };
        Ability::Activated(ActivatedAbility {
            condition: Some(threshold()),
            ..a
        })
        .with_text("Threshold — Sacrifice another creature or planeswalker: Loot gets -2/-0 until end of turn. Activate only if there are seven or more cards in your graveyard.")
    })
}
