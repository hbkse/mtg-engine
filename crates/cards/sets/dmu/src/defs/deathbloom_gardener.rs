use crate::helpers::*;
use crate::ids::DEATHBLOOM_GARDENER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Deathbloom Gardener: Deathtouch
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHBLOOM_GARDENER,
        "Deathbloom Gardener",
        "{2}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
