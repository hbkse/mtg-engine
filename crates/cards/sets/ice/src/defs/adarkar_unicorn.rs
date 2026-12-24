use crate::ids::ADARKAR_UNICORN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::{ManaRestriction, ManaType};

// Adarkar Unicorn: {T}: Add {U} or {C}{U}. Spend this mana only to pay cumulative upkeep costs.
pub fn card() -> CardDefinition {
    // "Add {U} or {C}{U}": a mana ability for each.
    let add = |mana: Vec<ManaType>| {
        Ability::mana_ability(
            vec![Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(mana),
                restriction: Some(ManaRestriction::only_cumulative_upkeep()),
                rider: None,
                persistent: false,
            },
        )
    };
    CardDefinition::creature(
        ADARKAR_UNICORN,
        "Adarkar Unicorn",
        "{1}{W}{W}",
        &["Unicorn"],
        2,
        2,
    )
    .with_ability(add(vec![ManaType::Blue]))
    .with_ability(add(vec![ManaType::Colorless, ManaType::Blue]))
}
