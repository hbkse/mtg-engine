use crate::ids::VULSHOK_SORCERER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Vulshok Sorcerer: Haste
// {T}: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VULSHOK_SORCERER,
        "Vulshok Sorcerer",
        "{1}{R}{R}",
        &["Human", "Shaman", "Sorcerer"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to any target."),
    )
}
