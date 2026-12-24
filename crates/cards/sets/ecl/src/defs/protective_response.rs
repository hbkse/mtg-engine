use crate::ids::PROTECTIVE_RESPONSE;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Protective Response: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Destroy target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PROTECTIVE_RESPONSE, "Protective Response", "{2}{W}")
        .with_keywords(&[Convoke])
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::Destroy(Objects::Target(0)),
        )
}
