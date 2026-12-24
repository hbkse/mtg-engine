use crate::helpers::*;
use crate::ids::KNOTVINE_MYSTIC;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Knotvine Mystic: {1}, {T}: Add {R}{G}{W}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNOTVINE_MYSTIC,
        "Knotvine Mystic",
        "{R}{G}{W}",
        &["Elf", "Druid"],
        2,
        2,
    )
    .with_ability(mana_ability(
        vec![mana("{1}"), Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![
            ManaType::Red,
            ManaType::Green,
            ManaType::White,
        ])),
    ))
}
