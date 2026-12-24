use crate::helpers::*;
use crate::ids::NIVIX_GUILDMAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Nivix Guildmage: {1}{U}{R}: Draw a card, then discard a card.
// {2}{U}{R}: Copy target instant or sorcery spell you control. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIVIX_GUILDMAGE,
        "Nivix Guildmage",
        "{U}{R}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}{U}{R}")], vec![], loot())
            .with_text("{1}{U}{R}: Draw a card, then discard a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}{R}")],
            vec![TargetSpec::object(instant_or_sorcery_spell().you_control())],
            Effect::copy_spell(0),
        )
        .with_text("{2}{U}{R}: Copy target instant or sorcery spell you control. You may choose new targets for the copy."),
    )
}
