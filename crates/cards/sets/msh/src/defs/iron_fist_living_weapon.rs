use crate::helpers::*;
use crate::ids::IRON_FIST_LIVING_WEAPON;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Iron Fist, Living Weapon: Whenever you cast a spell that targets a creature you control, Iron Fist gains "{T}: Iron Fist deals damage equal to his power to any other target" until end of turn.
pub fn card() -> CardDefinition {
    let punch = Ability::activated(
        vec![Cost::Tap],
        vec![TargetSpec::any_other_target(ObjectFilter::attached_self())],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        },
    )
    .with_text("{T}: Iron Fist deals damage equal to his power to any other target");
    CardDefinition::creature(
        IRON_FIST_LIVING_WEAPON,
        "Iron Fist, Living Weapon",
        "{2}{R}",
        &["Human", "Warrior", "Hero"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().targeting(creatures_you_control())),
            vec![],
            Effect::gain_ability(Objects::This, punch),
        )
        .with_text("Whenever you cast a spell that targets a creature you control, Iron Fist gains \"{T}: Iron Fist deals damage equal to his power to any other target\" until end of turn."),
    )
}
