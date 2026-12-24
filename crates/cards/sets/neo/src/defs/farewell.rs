use crate::ids::FAREWELL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Farewell: Choose one or more —
// • Exile all artifacts.
// • Exile all creatures.
// • Exile all enchantments.
// • Exile all graveyards.
pub fn card() -> CardDefinition {
    let all = |t: CardType| {
        (
            vec![],
            Effect::exile(Objects::Matching(ObjectFilter::permanent().with_type(t))),
        )
    };
    CardDefinition::sorcery(FAREWELL, "Farewell", "{4}{W}{W}")
        .modal_choose(
            4,
            false,
            vec![
                all(CardType::Artifact),
                all(CardType::Creature),
                all(CardType::Enchantment),
                (
                    vec![],
                    Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard())),
                ),
            ],
        )
        .choosing_at_least(1)
}
