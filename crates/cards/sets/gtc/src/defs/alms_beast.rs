use crate::ids::ALMS_BEAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Alms Beast: Creatures blocking or blocked by this creature have lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALMS_BEAST, "Alms Beast", "{2}{W}{B}", &["Beast"], 6, 6).with_ability(
        Ability::grant(
            ObjectFilter::creature().in_combat_with_source(),
            Keyword::Lifelink,
        ),
    )
}
