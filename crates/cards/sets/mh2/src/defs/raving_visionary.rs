use crate::helpers::{delirium, loot, mana};
use crate::ids::RAVING_VISIONARY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Raving Visionary: {U}, {T}: Draw a card, then discard a card.
// Delirium — {2}{U}, {T}: Draw a card. Activate only if there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVING_VISIONARY,
        "Raving Visionary",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{U}"), Cost::Tap], vec![], loot())
            .with_text("{U}, {T}: Draw a card, then discard a card."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(delirium()),
            ..ActivatedAbility::new(vec![mana("{2}{U}"), Cost::Tap], vec![], Effect::draw(1))
        })
        .with_text("Delirium — {2}{U}, {T}: Draw a card. Activate only if there are four or more card types among cards in your graveyard."),
    )
}
