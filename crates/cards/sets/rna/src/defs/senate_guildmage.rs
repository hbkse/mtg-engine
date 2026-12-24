use crate::helpers::*;
use crate::ids::SENATE_GUILDMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// Senate Guildmage: {W}, {T}: You gain 2 life.
// {U}, {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SENATE_GUILDMAGE,
        "Senate Guildmage",
        "{W}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{W}"), Cost::Tap], vec![], Effect::gain_life(2))
            .with_text("{W}, {T}: You gain 2 life."),
    )
    .with_ability(
        Ability::activated(vec![mana("{U}"), Cost::Tap], vec![], loot())
            .with_text("{U}, {T}: Draw a card, then discard a card."),
    )
}
