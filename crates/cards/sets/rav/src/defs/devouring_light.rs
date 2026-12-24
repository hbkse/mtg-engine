use crate::ids::DEVOURING_LIGHT;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Devouring Light: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Exile target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEVOURING_LIGHT, "Devouring Light", "{1}{W}{W}")
        .with_keywords(&[Convoke])
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::exile(Objects::Target(0)),
        )
}
