use crate::helpers::*;
use crate::ids::CLASS_F_SHUTTLECRAFT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Class-F Shuttlecraft: {T}: Add one mana of any color.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 6+.)
// 6+ | Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CLASS_F_SHUTTLECRAFT, "Class-F Shuttlecraft", "{3}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(2, 4)
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(Ability::station())
        .station_symbol(
            6,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::Keyword(Keyword::Vigilance),
            ],
            true,
        )
}
