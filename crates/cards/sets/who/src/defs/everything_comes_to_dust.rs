use crate::ids::EVERYTHING_COMES_TO_DUST;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Everything Comes to Dust: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Exile all creatures except those that share a creature type with a creature that convoked this spell, all artifacts, and all enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        EVERYTHING_COMES_TO_DUST,
        "Everything Comes to Dust",
        "{7}{W}{W}{W}",
    )
    .with_keywords(&[Keyword::Convoke])
    .spell(
        vec![],
        // All at once, and an artifact or enchantment creature is an
        // artifact or an enchantment, whatever types it shares.
        Effect::exile(Objects::Matching(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::creature().except(ObjectFilter::creature().shares(
                SharedQuality::CreatureType,
                ObjectFilter::creature().convoked_source(),
            )),
            ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
        ]))),
    )
}
