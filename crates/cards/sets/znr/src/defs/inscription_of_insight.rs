use crate::helpers::*;
use crate::ids::INSCRIPTION_OF_INSIGHT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Inscription of Insight: Kicker {2}{U}{U}
// Choose one. If this spell was kicked, choose any number instead.
// • Return up to two target creatures to their owners' hands.
// • Scry 2, then draw two cards.
// • Target player creates an X/X blue Illusion creature token, where X is the number of cards in their hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INSCRIPTION_OF_INSIGHT, "Inscription of Insight", "{3}{U}")
        .with_ability(Ability::kicker("{2}{U}{U}"))
        .modal(vec![
            (
                vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
                Effect::ReturnToHand(Objects::EachTarget),
            ),
            (vec![], Effect::seq(vec![Effect::scry(2), Effect::draw(2)])),
            (
                vec![TargetSpec::player()],
                Effect::sized_tokens_for(
                    PlayerRef::Target(0),
                    token("znr", token_ids::ILLUSION_X_X_BLUE),
                    Amount::Fixed(1),
                    count(ObjectFilter::card_in_hand().controlled_by_target(0)),
                ),
            ),
        ])
        .choosing_more_if(Condition::Kicked, 1, 3)
}
