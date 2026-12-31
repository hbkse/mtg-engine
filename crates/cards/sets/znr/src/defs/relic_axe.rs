use crate::ids::RELIC_AXE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Relic Axe: When this Equipment enters, attach it to target creature you control.
// Equipped creature gets +1/+1. If it's a Warrior, it gets +2/+1 instead.
// Equip {2}
pub fn card() -> CardDefinition {
    let warrior = || Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::permanent().subtype("Warrior"),
    };
    let pt = |p: i32, t: i32| StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(p),
        toughness: Amount::Fixed(t),
    };
    CardDefinition::equipment(RELIC_AXE, "Relic Axe", "{2}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target creature you control."),
        )
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(warrior())),
            pt(1, 1),
        ))
        .with_ability(Ability::as_long_as(warrior(), pt(2, 1)))
}
