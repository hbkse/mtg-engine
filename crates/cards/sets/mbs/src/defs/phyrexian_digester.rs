use crate::ids::PHYREXIAN_DIGESTER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Phyrexian Digester: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_DIGESTER,
        "Phyrexian Digester",
        "{3}",
        &["Phyrexian", "Construct"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Infect])
}
