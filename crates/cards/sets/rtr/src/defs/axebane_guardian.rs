use crate::helpers::*;
use crate::ids::AXEBANE_GUARDIAN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Axebane Guardian: Defender
// {T}: Add X mana in any combination of colors, where X is the number of creatures you control with defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AXEBANE_GUARDIAN,
        "Axebane Guardian",
        "{2}{G}",
        &["Human", "Druid"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(tap_mana_ability(Effect::produce(
        ManaProduce::AnyCombination {
            count: count(creatures_you_control().with_keyword(Keyword::Defender)),
            options: all_colors(),
            colors_of: None,
        },
    )))
}
