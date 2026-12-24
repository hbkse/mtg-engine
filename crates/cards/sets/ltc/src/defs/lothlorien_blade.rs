use crate::helpers::*;
use crate::ids::LOTHLORIEN_BLADE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Lothlórien Blade: Whenever equipped creature attacks, it deals damage equal to its power to target creature defending player controls.
// Equip Elf {2}
// Equip {5}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(LOTHLORIEN_BLADE, "Lothlórien Blade", "{3}", "{5}")
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![TargetSpec::object(
                    ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
                )],
                Effect::DealDamage {
                    from: Objects::Triggering,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("Whenever equipped creature attacks, it deals damage equal to its power to target creature defending player controls."),
        )
        .with_ability(Ability::EquipQuality {
            cost: cost("{2}"),
            filter: ObjectFilter::creature().subtype("Elf"),
        })
}
