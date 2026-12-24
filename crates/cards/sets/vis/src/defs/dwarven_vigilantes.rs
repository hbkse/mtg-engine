use crate::helpers::*;
use crate::ids::DWARVEN_VIGILANTES;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dwarven Vigilantes: Whenever this creature attacks and isn't blocked, you may have it deal damage equal to its power to target creature. If you do, this creature assigns no combat damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWARVEN_VIGILANTES,
        "Dwarven Vigilantes",
        "{2}{R}",
        &["Dwarf"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    deals_its(Objects::This, DamageTo::Target(0), Quantity::Power),
                    Effect::restrict(Objects::This, Restriction::AssignsNoCombatDamage),
                ])),
            },
        )
        .with_text("Whenever this creature attacks and isn't blocked, you may have it deal damage equal to its power to target creature. If you do, this creature assigns no combat damage this turn."),
    )
}
