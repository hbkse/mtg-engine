use crate::helpers::*;
use crate::ids::WIZARDS_STAFF;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Wizard's Staff: Equipped creature has prowess. (Whenever its controller casts a noncreature spell, that creature gets +1/+1 until end of turn.)
// If a triggered ability of equipped creature triggers, that ability triggers an additional time.
// Equip Wizard {1}
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WIZARDS_STAFF, "Wizard's Staff", "{1}{U}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::prowess()),
        }))
        .with_ability(Ability::Static(StaticAbility::TriggersAdditionalTime {
            sources: ObjectFilter::attached(),
            cause: None,
        }))
        .with_ability(Ability::EquipQuality {
            cost: cost("{1}"),
            filter: ObjectFilter::creature().subtype("Wizard"),
        })
        .with_ability(Ability::equip("{3}"))
}
