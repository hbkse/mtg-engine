use crate::ids::EXCRUCIATOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Excruciator: Damage that would be dealt by this creature can't be prevented.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EXCRUCIATOR, "Excruciator", "{6}{R}{R}", &["Avatar"], 7, 7)
        // Rule 615.12: all its damage, combat and noncombat.
        .with_ability(Ability::Static(
            StaticAbility::damage_from_cant_be_prevented(ObjectFilter::attached_self()),
        ))
}
