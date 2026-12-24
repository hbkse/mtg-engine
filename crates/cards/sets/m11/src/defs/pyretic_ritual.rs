use crate::ids::PYRETIC_RITUAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Red;

// Pyretic Ritual: Add {R}{R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PYRETIC_RITUAL, "Pyretic Ritual", "{1}{R}").spell(
        vec![],
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![Red, Red, Red]),
            restriction: None,
            rider: None,
            persistent: false,
        },
    )
}
