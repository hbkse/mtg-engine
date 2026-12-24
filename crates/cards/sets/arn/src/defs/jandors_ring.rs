use crate::helpers::*;
use crate::ids::JANDORS_RING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Jandor's Ring: {2}, {T}, Discard the last card you drew this turn: Draw a
// card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JANDORS_RING, "Jandor's Ring", "{6}").with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::Tap,
                Cost::DiscardMatching(
                    ObjectFilter::card_in_hand().with(Predicate::LastDrawnThisTurn),
                ),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, {T}, Discard the last card you drew this turn: Draw a card."),
    )
}
