use crate::helpers::*;
use crate::ids::CONSUMING_FERVOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Consuming Fervor: Enchant creature
// Enchanted creature gets +3/+3 and has "At the beginning of your upkeep, put a -1/-1 counter on this creature."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CONSUMING_FERVOR,
        "Consuming Fervor",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::You),
                vec![],
                put_counters(Objects::This, CounterKind::MinusOneMinusOne, 1),
            )
            .with_text("At the beginning of your upkeep, put a -1/-1 counter on this creature."),
        ),
    }))
}
