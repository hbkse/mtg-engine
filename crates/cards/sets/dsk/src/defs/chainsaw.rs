use crate::helpers::*;
use crate::ids::CHAINSAW;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chainsaw: When this Equipment enters, it deals 3 damage to up to one target creature.
// Whenever one or more creatures die, put a rev counter on this Equipment.
// Equipped creature gets +X/+0, where X is the number of rev counters on this Equipment.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CHAINSAW, "Chainsaw", "{1}{R}", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().up_to(Amount::Fixed(1))],
                mtg_engine_core::effect::Effect::damage(3, 0),
            )
            .with_text(
                "When this Equipment enters, it deals 3 damage to up to one target creature.",
            ),
        )
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(EventFilter::dies(ObjectFilter::creature())),
                vec![],
                put_counters(Objects::This, named("rev"), 1),
            )
            .with_text("Whenever one or more creatures die, put a rev counter on this Equipment."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(named("rev")),
            },
            toughness: Amount::Fixed(0),
        }))
}
