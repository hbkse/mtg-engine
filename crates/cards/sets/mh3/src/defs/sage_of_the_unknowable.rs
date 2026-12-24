use crate::helpers::*;
use crate::ids::SAGE_OF_THE_UNKNOWABLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sage of the Unknowable: {T}: Add {C}. Spend this mana only to cast a colorless spell or to activate an ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAGE_OF_THE_UNKNOWABLE,
        "Sage of the Unknowable",
        "{1}{U}",
        &["Human", "Wizard"],
        0,
        4,
    )
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Colorless]),
        // Rule 106.6: colorless spells and any activated ability.
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().colorless()),
            abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any)),
            other_costs: false,
            equip_abilities: false,
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
