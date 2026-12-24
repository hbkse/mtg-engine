use crate::helpers::*;
use crate::ids::SOLDEVI_MACHINIST;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Soldevi Machinist: {T}: Add {C}{C}. Spend this mana only to activate abilities of artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLDEVI_MACHINIST,
        "Soldevi Machinist",
        "{1}{U}",
        &["Human", "Wizard", "Artificer"],
        1,
        1,
    )
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Colorless; 2]),
            restriction: Some(ManaRestriction {
                // "Artifacts" without a zone are permanents (109.2), not cards elsewhere.
                abilities_of: Some(artifact()),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    ))
}
