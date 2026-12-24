use crate::helpers::*;
use crate::ids::GREENWEAVER_DRUID;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Greenweaver Druid: {T}: Add {G}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREENWEAVER_DRUID,
        "Greenweaver Druid",
        "{2}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Green, ManaType::Green]),
        restriction: None,
        rider: None,
        persistent: false,
    }))
}
