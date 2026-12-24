use crate::ids::SOULSCOUR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Soulscour: Destroy all nonartifact permanents.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOULSCOUR, "Soulscour", "{7}{W}{W}{W}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().not_type(CardType::Artifact),
        )),
    )
}
