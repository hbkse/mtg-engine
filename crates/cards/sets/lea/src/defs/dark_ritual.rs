use crate::ids::DARK_RITUAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Black;

// Dark Ritual: Add {B}{B}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DARK_RITUAL, "Dark Ritual", "{B}").spell(
        vec![],
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![Black, Black, Black]),
            restriction: None,
            rider: None,
            persistent: false,
        },
    )
}
