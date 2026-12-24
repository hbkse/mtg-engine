use crate::ids::SUNBOND;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Sunbond: Enchant creature
// Enchanted creature has "Whenever you gain life, put that many +1/+1 counters on this creature."
pub fn card() -> CardDefinition {
    CardDefinition::aura(SUNBOND, "Sunbond", "{3}{W}", ObjectFilter::creature()).with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::gains_life(Who::You, false),
                    vec![],
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::EventAmount,
                    },
                )
                .with_text(
                    "Whenever you gain life, put that many +1/+1 counters on this creature.",
                ),
            ),
        }),
    )
}
