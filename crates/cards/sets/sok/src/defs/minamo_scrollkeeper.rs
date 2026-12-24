use crate::ids::MINAMO_SCROLLKEEPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Minamo Scrollkeeper: Defender
// Your maximum hand size is increased by one.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINAMO_SCROLLKEEPER,
        "Minamo Scrollkeeper",
        "{1}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::Static(StaticAbility::MaximumHandSizeChange(
        Amount::Fixed(1),
    )))
}
