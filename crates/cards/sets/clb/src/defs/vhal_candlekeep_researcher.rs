use crate::helpers::*;
use crate::ids::VHAL_CANDLEKEEP_RESEARCHER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Vhal, Candlekeep Researcher: Vigilance
// {T}: Add an amount of {C} equal to Vhal's toughness. This mana can't be spent to cast spells from your hand.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VHAL_CANDLEKEEP_RESEARCHER,
        "Vhal, Candlekeep Researcher",
        "{3}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::ChoiceCounted {
            options: vec![ManaType::Colorless],
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Toughness,
            },
        },
        // Rule 106.6: any spell cast from anywhere but a hand, any
        // ability, or any other cost.
        restriction: Some(ManaRestriction {
            other_costs: true,
            equip_abilities: false,
            spells: Some(ObjectFilter::spell().not_cast_from_hand()),
            abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any)),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
    .with_keywords(&[Keyword::ChooseABackground])
}
