use crate::helpers::*;
use crate::ids::CRESCENDO_OF_WAR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Crescendo of War: At the beginning of each upkeep, put a strife counter on this enchantment.
// Attacking creatures get +1/+0 for each strife counter on this enchantment.
// Blocking creatures you control get +1/+0 for each strife counter on this enchantment.
pub fn card() -> CardDefinition {
    let strife = || CounterKind::Named("strife".into());
    let boost = |filter: ObjectFilter| {
        Ability::Static(StaticAbility::ModifyPowerToughness {
            filter,
            power: counters_on_this(strife()),
            toughness: Amount::Fixed(0),
        })
    };
    CardDefinition::enchantment(CRESCENDO_OF_WAR, "Crescendo of War", "{3}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                put_counters(Objects::This, strife(), 1),
            )
            .with_text(
                "At the beginning of each upkeep, put a strife counter on this enchantment.",
            ),
        )
        .with_ability(boost(ObjectFilter::creature().attacking()))
        .with_ability(boost(creatures_you_control().is_blocking()))
}
