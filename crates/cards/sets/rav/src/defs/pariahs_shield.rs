use crate::ids::PARIAHS_SHIELD;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Pariah's Shield: All damage that would be dealt to you is dealt to equipped creature instead.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(PARIAHS_SHIELD, "Pariah's Shield", "{5}", "{3}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::damage_to_player(Who::You, None, None),
            instead: Instead::RedirectTo(ObjectFilter::attached()),
        }),
    )
}
