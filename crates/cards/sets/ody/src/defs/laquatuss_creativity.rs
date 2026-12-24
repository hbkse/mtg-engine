use crate::helpers::*;
use crate::ids::LAQUATUSS_CREATIVITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Laquatus's Creativity: Target player draws cards equal to the number of cards in their hand, then discards that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAQUATUSS_CREATIVITY, "Laquatus's Creativity", "{4}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            // "That many": the number drawn from, not what was drawn (608.2c).
            Effect::NoteNumber(count(ObjectFilter::card_in_hand().controlled_by_target(0))),
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::ChosenNumber,
            },
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(Amount::ChosenNumber),
            },
        ]),
    )
}
