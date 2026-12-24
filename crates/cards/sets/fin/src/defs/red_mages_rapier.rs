use crate::helpers::*;
use crate::ids::RED_MAGES_RAPIER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect};
use mtg_engine_core::target::ObjectFilter;

// Red Mage's Rapier: Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach this to it.)
// Equipped creature has "Whenever you cast a noncreature spell, this creature gets +2/+0 until end of turn" and is a Wizard in addition to its other types.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(RED_MAGES_RAPIER, "Red Mage's Rapier", "{1}{R}", "{3}")
        .with_ability(Ability::job_select())
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::casts(Who::You, noncreature_spell()),
                    vec![],
                    Effect::pump_self(2, 0),
                )
                .with_text("Whenever you cast a noncreature spell, this creature gets +2/+0 until end of turn"),
            ),
        }))
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Wizard"]),
            ..Default::default()
        }))
}
