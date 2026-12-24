use crate::helpers::*;
use crate::ids::MISHRAS_WORKSHOP;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Mishra's Workshop: {T}: Add {C}{C}{C}. Spend this mana only to cast artifact spells.
pub fn card() -> CardDefinition {
    CardDefinition::land(MISHRAS_WORKSHOP, "Mishra's Workshop").with_ability(tap_mana_ability(
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Colorless; 3]),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(CardType::Artifact)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    ))
}
