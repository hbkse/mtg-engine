use crate::helpers::*;
use crate::ids::LIFESPRING_DRUID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Lifespring Druid: {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIFESPRING_DRUID,
        "Lifespring Druid",
        "{2}{G}",
        &["Elf", "Druid"],
        2,
        1,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
