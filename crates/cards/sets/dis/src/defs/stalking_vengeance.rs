use crate::helpers::*;
use crate::ids::STALKING_VENGEANCE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Stalking Vengeance: Haste
// Whenever another creature you control dies, it deals damage equal to its power to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STALKING_VENGEANCE,
        "Stalking Vengeance",
        "{5}{R}{R}",
        &["Avatar"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other()),
            vec![TargetSpec::player_or_planeswalker()],
            // The dying creature deals damage as it last existed.
            Effect::DealDamage {
                from: Objects::Triggering,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("Whenever another creature you control dies, it deals damage equal to its power to target player or planeswalker."),
    )
}
