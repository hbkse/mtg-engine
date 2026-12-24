use crate::helpers::*;
use crate::ids::MALEFIC_SCYTHE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Malefic Scythe: This Equipment enters with a soul counter on it.
// Equipped creature gets +1/+1 for each soul counter on this Equipment.
// Whenever equipped creature dies, put a soul counter on this Equipment.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    let souls = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("soul")),
    };
    CardDefinition::equipment(MALEFIC_SCYTHE, "Malefic Scythe", "{1}{B}", "{1}")
        // Rule 614.1c.
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("soul"),
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: souls(),
            toughness: souls(),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("soul"),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever equipped creature dies, put a soul counter on this Equipment."),
        )
}
