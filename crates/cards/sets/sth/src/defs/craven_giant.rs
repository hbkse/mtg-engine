use crate::ids::CRAVEN_GIANT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Craven Giant: This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRAVEN_GIANT, "Craven Giant", "{2}{R}", &["Giant"], 4, 1).with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }),
    )
}
