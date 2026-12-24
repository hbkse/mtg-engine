use crate::helpers::*;
use crate::ids::SWORD_OF_THE_SQUEAK;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Sword of the Squeak: Equipped creature gets +1/+1 for each creature you control with base power or toughness 1.
// Whenever a Hamster, Mouse, Rat, or Squirrel you control enters, you may attach this Equipment to that creature.
// Equip {2}
pub fn card() -> CardDefinition {
    // Rule 208.4b: after effects that set it, before those that modify it.
    let base_is_one = |what: Quantity| {
        let base = || Amount::Quantity {
            of: Objects::Affected,
            what: what.clone(),
        };
        ObjectFilter::creature()
            .amount_for_it_at_least(base(), 1)
            .except(ObjectFilter::creature().amount_for_it_at_least(base(), 2))
    };
    let ones = || {
        count(creatures_you_control().any_of(vec![
            base_is_one(Quantity::BasePower),
            base_is_one(Quantity::BaseToughness),
        ]))
    };
    CardDefinition::equipment(SWORD_OF_THE_SQUEAK, "Sword of the Squeak", "{2}", "{2}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: ones(),
            toughness: ones(),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .subtype("Hamster")
                        .subtype("Mouse")
                        .subtype("Rat")
                        .subtype("Squirrel")
                        .you_control(),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Attach {
                        what: Objects::This,
                        to: Objects::Triggering,
                    }),
                },
            )
            .with_text("Whenever a Hamster, Mouse, Rat, or Squirrel you control enters, you may attach this Equipment to that creature."),
        )
}
