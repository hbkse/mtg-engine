use crate::ids::GHITU_FIRE_EATER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Ghitu Fire-Eater: {T}, Sacrifice this creature: It deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHITU_FIRE_EATER,
        "Ghitu Fire-Eater",
        "{2}{R}",
        &["Human", "Nomad"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            // Rule 608.2h: its power as it last existed.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text(
            "{T}, Sacrifice this creature: It deals damage equal to its power to any target.",
        ),
    )
}
