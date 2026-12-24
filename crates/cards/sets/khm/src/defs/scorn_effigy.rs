use crate::ids::SCORN_EFFIGY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};

// Scorn Effigy: Foretell {0}
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCORN_EFFIGY, "Scorn Effigy", "{3}", &["Scarecrow"], 2, 3)
        .also_type(CardType::Artifact)
        .with_ability(Ability::foretell("{0}"))
}
