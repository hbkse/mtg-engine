use crate::helpers::*;
use crate::ids::CINDER_SHADE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Cinder Shade: {B}: This creature gets +1/+1 until end of turn.
// {R}, Sacrifice this creature: It deals damage equal to its power to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CINDER_SHADE, "Cinder Shade", "{1}{B}{R}", &["Shade"], 1, 1)    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("{B}: This creature gets +1/+1 until end of turn."),
    )    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("{R}, Sacrifice this creature: It deals damage equal to its power to target creature."),
    )
}
