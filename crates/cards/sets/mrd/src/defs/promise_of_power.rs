use crate::helpers::*;
use crate::ids::PROMISE_OF_POWER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Promise of Power: Choose one —
// • You draw five cards and you lose 5 life.
// • Create an X/X black Demon creature token with flying, where X is the number of cards in your hand.
// Entwine {4} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PROMISE_OF_POWER, "Promise of Power", "{2}{B}{B}{B}")
        .with_ability(Ability::entwine("{4}"))
        .modal(vec![
            (
                vec![],
                Effect::seq(vec![Effect::draw(5), lose(5, PlayerRef::Controller)]),
            ),
            (
                vec![],
                Effect::sized_tokens(
                    token("mrd", token_ids::DEMON_X_X_BLACK),
                    Amount::Fixed(1),
                    cards_in_your_hand(),
                ),
            ),
        ])
}
