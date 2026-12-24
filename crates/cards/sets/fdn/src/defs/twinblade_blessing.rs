use crate::ids::TWINBLADE_BLESSING;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Twinblade Blessing: Flash. Enchant creature. Enchanted creature has double strike.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TWINBLADE_BLESSING,
        "Twinblade Blessing",
        "{1}{W}{W}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::grant(ObjectFilter::attached(), DoubleStrike))
}
