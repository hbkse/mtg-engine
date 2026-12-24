use crate::helpers::*;
use crate::ids::BLACK_MAGES_ROD;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Black Mage's Rod: Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach this to it.)
// Equipped creature gets +1/+0, has "Whenever you cast a noncreature spell, this creature deals 1 damage to each opponent," and is a Wizard in addition to its other types.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BLACK_MAGES_ROD, "Black Mage's Rod", "{1}{B}", "{3}")
        .with_ability(Ability::job_select())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::casts(Who::You, noncreature_spell()),
                    vec![],
                    damage_each_opponent(1),
                )
                .with_text("Whenever you cast a noncreature spell, this creature deals 1 damage to each opponent"),
            ),
        }))
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Wizard"]),
            ..Default::default()
        }))
}
