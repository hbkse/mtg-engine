use crate::ids::HEDRON_CRAWLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaType::Colorless;

// Hedron Crawler: {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEDRON_CRAWLER,
        "Hedron Crawler",
        "{2}",
        &["Construct"],
        0,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::tap_for_mana(Colorless))
}
