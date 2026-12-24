use crate::ids::FINAL_ACT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Final Act: Choose one or more —
// • Destroy all creatures.
// • Destroy all planeswalkers.
// • Destroy all battles.
// • Exile all graveyards.
// • Each opponent loses all counters.
pub fn card() -> CardDefinition {
    let destroy_all = |t: CardType| {
        (
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::permanent().with_type(t))),
        )
    };
    CardDefinition::sorcery(FINAL_ACT, "Final Act", "{4}{B}{B}")
        .modal_choose(
            5,
            false,
            vec![
                destroy_all(CardType::Creature),
                destroy_all(CardType::Planeswalker),
                destroy_all(CardType::Battle),
                (
                    vec![],
                    Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard())),
                ),
                (vec![], Effect::LoseAllCounters(PlayerRef::EachOpponent)),
            ],
        )
        .choosing_at_least(1)
}
