use crate::helpers::*;
use crate::ids::TEAM_PENNANT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Team Pennant: Equipped creature gets +1/+1 and has vigilance and trample.
// Equip creature token {1}
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(TEAM_PENNANT, "Team Pennant", "{1}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
        .with_ability(Ability::EquipQuality {
            cost: cost("{1}"),
            filter: ObjectFilter::creature().token(true),
        })
}
