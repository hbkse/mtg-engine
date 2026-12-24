use crate::helpers::*;
use crate::ids::HINT_OF_INSANITY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hint of Insanity: Target player reveals their hand. That player discards all nonland cards with the same name as another card in their hand.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    CardDefinition::sorcery(HINT_OF_INSANITY, "Hint of Insanity", "{2}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Reveal(Objects::Matching(hand())),
            // "Another card": it and at least one more have that name.
            Effect::DiscardObjects(Objects::Matching(
                hand()
                    .not_type(CardType::Land)
                    .amount_for_it_at_least(count(hand().same_name_as(Objects::Affected)), 2),
            )),
        ]),
    )
}
