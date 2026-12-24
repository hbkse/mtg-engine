use crate::ids::MERCILESS_EVICTION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Merciless Eviction: Choose one —
// • Exile all artifacts.
// • Exile all creatures.
// • Exile all enchantments.
// • Exile all planeswalkers.
pub fn card() -> CardDefinition {
    let exile_all = |t: CardType| {
        (
            vec![],
            Effect::exile(Objects::Matching(ObjectFilter::permanent().with_type(t))),
        )
    };
    CardDefinition::sorcery(MERCILESS_EVICTION, "Merciless Eviction", "{4}{W}{B}").modal(vec![
        exile_all(CardType::Artifact),
        exile_all(CardType::Creature),
        exile_all(CardType::Enchantment),
        exile_all(CardType::Planeswalker),
    ])
}
