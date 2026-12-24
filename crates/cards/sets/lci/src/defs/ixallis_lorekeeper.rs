use crate::helpers::*;
use crate::ids::IXALLIS_LOREKEEPER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ixalli's Lorekeeper: {T}: Add one mana of any color. Spend this mana only to cast a Dinosaur spell or activate an ability of a Dinosaur source.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IXALLIS_LOREKEEPER,
        "Ixalli's Lorekeeper",
        "{G}",
        &["Human", "Druid"],
        1,
        1,
    )
    // Rule 106.6.
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        },
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().subtype("Dinosaur")),
            abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any).subtype("Dinosaur")),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
