use crate::helpers::*;
use crate::ids::RAG_MAN;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rag Man: {B}{B}{B}, {T}: Target opponent reveals their hand and discards a creature card at random. Activate only during your turn.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    CardDefinition::creature(RAG_MAN, "Rag Man", "{2}{B}{B}", &["Human", "Minion"], 2, 1)
        .with_ability(
            activated(
                vec![mana("{B}{B}{B}"), Cost::Tap],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    // Rule 701.20a.
                    Effect::Reveal(Objects::Matching(hand())),
                    Effect::DiscardMatchingAtRandom {
                        player: PlayerRef::Target(0),
                        filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                        count: Amount::Fixed(1),
                    },
                ]),
                false,
                false,
                Some(Condition::YourTurn),
            )
            .with_text("{B}{B}{B}, {T}: Target opponent reveals their hand and discards a creature card at random. Activate only during your turn."),
        )
}
