use crate::ids::CORE_PROWLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Core Prowler: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// When this creature dies, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORE_PROWLER,
        "Core Prowler",
        "{4}",
        &["Phyrexian", "Horror"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Infect])
    .with_ability(
        Ability::when_dies(Effect::Proliferate)
            .with_text("When this creature dies, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)"),
    )
}
