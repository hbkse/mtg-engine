use crate::helpers::*;
use crate::ids::HARABAZ_DRUID;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Harabaz Druid: {T}: Add X mana of any one color, where X is the number of Allies you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARABAZ_DRUID,
        "Harabaz Druid",
        "{1}{G}",
        &["Human", "Druid", "Ally"],
        0,
        1,
    )
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::ChoiceCounted {
            options: all_colors(),
            count: count(ObjectFilter::creature().you_control().subtype("Ally")),
        },
        restriction: None,
        rider: None,
        persistent: false,
    }))
}
