use crate::helpers::*;
use crate::ids::OMEN_HAWKER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Omen Hawker: {T}: Add {C}{U}. Spend this mana only to activate abilities.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OMEN_HAWKER,
        "Omen Hawker",
        "{U}",
        &["Octopus", "Advisor"],
        1,
        1,
    )
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Colorless, ManaType::Blue]),
        restriction: Some(ManaRestriction {
            equip_abilities: false,
            spells: None,
            abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any)),
            other_costs: false,
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
