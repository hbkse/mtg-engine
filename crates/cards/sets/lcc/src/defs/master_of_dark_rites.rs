use crate::helpers::*;
use crate::ids::MASTER_OF_DARK_RITES;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Master of Dark Rites: {T}, Sacrifice another creature: Add {B}{B}{B}. Spend this mana only to cast Vampire, Cleric, and/or Demon spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_OF_DARK_RITES,
        "Master of Dark Rites",
        "{B}",
        &["Vampire", "Cleric"],
        1,
        1,
    )
    .with_ability(mana_ability(
        vec![
            Cost::Tap,
            Cost::SacrificeMatching(creatures_you_control().other()),
        ],
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Black; 3]),
            // Rule 106.6.
            restriction: Some(ManaRestriction {
                spells: Some(
                    ObjectFilter::spell()
                        .subtype("Vampire")
                        .subtype("Cleric")
                        .subtype("Demon"),
                ),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    ))
}
