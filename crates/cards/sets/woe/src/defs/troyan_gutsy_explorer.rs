use crate::helpers::*;
use crate::ids::TROYAN_GUTSY_EXPLORER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Troyan, Gutsy Explorer: {T}: Add {G}{U}. Spend this mana only to cast spells with mana value 5 or greater or spells with {X} in their mana costs.
// {U}, {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TROYAN_GUTSY_EXPLORER,
        "Troyan, Gutsy Explorer",
        "{1}{G}{U}",
        &["Vedalken", "Scout"],
        1,
        3,
    )
    .legendary()
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Green, ManaType::Blue]),
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().any_of(vec![
                ObjectFilter::spell().min_mana_value(5),
                ObjectFilter::spell().x_in_mana_cost(),
            ])),
            abilities_of: None,
            other_costs: false,
            equip_abilities: false,
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![],
            draw_then_discard(1, 1),
        )
        .with_text("{U}, {T}: Draw a card, then discard a card."),
    )
}
