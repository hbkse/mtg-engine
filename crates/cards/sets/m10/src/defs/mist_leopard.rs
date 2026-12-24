use crate::ids::MIST_LEOPARD;
use mtg_engine_core::ability::Keyword::Shroud;
use mtg_engine_core::card::CardDefinition;

// Mist Leopard: Shroud (This creature can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIST_LEOPARD, "Mist Leopard", "{3}{G}", &["Cat"], 3, 2)
        .with_keywords(&[Shroud])
}
