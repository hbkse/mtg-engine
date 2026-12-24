use crate::helpers::*;
use crate::ids::PRISMATIC_GEOSCOPE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Prismatic Geoscope: This artifact enters tapped.
// Domain — {T}: Add X mana in any combination of colors, where X is the number of basic land types among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PRISMATIC_GEOSCOPE, "Prismatic Geoscope", "{5}")
        .with_ability(Ability::enters_tapped())
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::AnyCombination {
                count: domain(),
                options: all_colors(),
                colors_of: None,
            },
        )))
}
