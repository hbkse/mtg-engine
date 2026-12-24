use crate::ids::WARRIORS_BLADES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Warrior's Blades: When this Equipment enters, it deals 3 damage to any target and you gain 3 life. Equipped creature gets +2/+1. Equip {3}. This ability costs {1} less to activate for each +1/+1 counter on the creature it targets.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WARRIORS_BLADES, "Warrior's Blades", "{2}{R}{W}")
        .with_subtypes(&["Equipment"])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::any_target()],
                Effect::seq(vec![Effect::damage(3, 0), Effect::gain_life(3)]),
            )
            .with_text(
                "When this Equipment enters, it deals 3 damage to any target and you gain 3 life.",
            ),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
        .with_ability(Ability::EquipCostsLess {
            cost: ManaCost::parse("{3}").unwrap(),
            less: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Counters(CounterKind::PlusOnePlusOne),
            },
        })
}
