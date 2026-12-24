use crate::helpers::*;
use crate::ids::WHITE_MAGES_STAFF;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect};
use mtg_engine_core::target::ObjectFilter;

// White Mage's Staff: Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach this to it.)
// Equipped creature gets +1/+1, has "Whenever this creature attacks, you gain 1 life," and is a Cleric in addition to its other types.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(WHITE_MAGES_STAFF, "White Mage's Staff", "{1}{W}", "{3}")
        .with_ability(Ability::job_select())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(Trigger::this_attacks(), vec![], Effect::gain_life(1))
                    .with_text("Whenever this creature attacks, you gain 1 life"),
            ),
        }))
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Cleric"]),
            ..Default::default()
        }))
}
