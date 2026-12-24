use crate::helpers::*;
use crate::ids::ABYSSAL_HUNTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Abyssal Hunter: {B}, {T}: Tap target creature. This creature deals damage equal to its power to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABYSSAL_HUNTER,
        "Abyssal Hunter",
        "{3}{B}",
        &["Human", "Assassin"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            ]),
        )
        .with_text("{B}, {T}: Tap target creature. This creature deals damage equal to its power to that creature."),
    )
}
