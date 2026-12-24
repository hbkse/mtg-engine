use crate::ids::SEETHING_SONG;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Seething Song: Add {R}{R}{R}{R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEETHING_SONG, "Seething Song", "{2}{R}").spell(
        vec![],
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![Red, Red, Red, Red, Red]),
            restriction: None,
            rider: None,
            persistent: false,
        },
    )
}
