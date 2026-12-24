use crate::ids::LEOPARD_SPOTTED_JIAO;
use mtg_engine_core::card::CardDefinition;

// Leopard-Spotted Jiao: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEOPARD_SPOTTED_JIAO,
        "Leopard-Spotted Jiao",
        "{1}{R}",
        &["Beast"],
        3,
        1,
    )
}
