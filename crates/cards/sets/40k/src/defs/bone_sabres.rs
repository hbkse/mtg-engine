use crate::helpers::*;
use crate::ids::BONE_SABRES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Bone Sabres: Whenever equipped creature attacks, put four +1/+1 counters on it.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BONE_SABRES, "Bone Sabres", "{2}{G}", "{3}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            put_counters(Objects::Triggering, CounterKind::PlusOnePlusOne, 4),
        )
        .with_text("Whenever equipped creature attacks, put four +1/+1 counters on it."),
    )
}
