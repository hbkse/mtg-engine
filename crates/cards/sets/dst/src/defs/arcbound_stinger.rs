use crate::ids::ARCBOUND_STINGER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

// Arcbound Stinger: Flying
// Modular 1 (This creature enters with a +1/+1 counter on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCBOUND_STINGER,
        "Arcbound Stinger",
        "{2}",
        &["Insect"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .modular(1)
}
