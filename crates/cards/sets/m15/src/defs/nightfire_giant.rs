use crate::helpers::*;
use crate::ids::NIGHTFIRE_GIANT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nightfire Giant: This creature gets +1/+1 as long as you control a Mountain.
// {4}{R}: This creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTFIRE_GIANT,
        "Nightfire Giant",
        "{4}{B}",
        &["Zombie", "Giant"],
        4,
        3,
    )
    .with_ability(self_static(
        control_at_least(ObjectFilter::permanent().subtype("Mountain"), 1),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{4}{R}")],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{4}{R}: This creature deals 2 damage to any target."),
    )
}
