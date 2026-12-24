use crate::helpers::*;
use crate::ids::STALLION_OF_ASHMOUTH;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::CardDefinition;

// Stallion of Ashmouth: Delirium — {1}{B}: This creature gets +1/+1 until end of turn. Activate only if there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STALLION_OF_ASHMOUTH,
        "Stallion of Ashmouth",
        "{3}{B}",
        &["Nightmare", "Horse"],
        3,
        3,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(delirium()),
            ..ActivatedAbility::new(
                vec![mana("{1}{B}")],
                vec![],
                mtg_engine_core::effect::Effect::Pump {
                    what: mtg_engine_core::effect::Objects::This,
                    power: mtg_engine_core::effect::Amount::Fixed(1),
                    toughness: mtg_engine_core::effect::Amount::Fixed(1),
                },
            )
        })
        .with_text("Delirium — {1}{B}: This creature gets +1/+1 until end of turn. Activate only if there are four or more card types among cards in your graveyard."),
    )
}
