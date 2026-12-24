use crate::ids::CULTIVATOR_DRONE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Cultivator Drone: Devoid (This card has no color.)
// {T}: Add {C}. Spend this mana only to cast a colorless spell, activate an ability of a colorless permanent, or pay a cost that contains {C}. ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CULTIVATOR_DRONE,
        "Cultivator Drone",
        "{2}{U}",
        &["Eldrazi", "Drone"],
        2,
        3,
    )
    .devoid()
    // Rules 106.6 / 107.4c.
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Colorless]),
                restriction: Some(ManaRestriction {
                    spells: Some(ObjectFilter::spell().colorless()),
                    abilities_of: Some(ObjectFilter::permanent().colorless()),
                    costs_with_colorless_symbol: true,
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        )
    }))
}
