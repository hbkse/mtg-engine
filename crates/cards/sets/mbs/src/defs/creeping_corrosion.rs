use crate::ids::CREEPING_CORROSION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Creeping Corrosion: Destroy all artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CREEPING_CORROSION, "Creeping Corrosion", "{2}{G}{G}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )),
    )
}
