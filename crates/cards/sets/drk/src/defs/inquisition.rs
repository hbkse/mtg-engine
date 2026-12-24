use crate::helpers::*;
use crate::ids::INQUISITION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Inquisition: Target player reveals their hand. Inquisition deals damage to that player equal to the number of white cards in their hand.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    CardDefinition::sorcery(INQUISITION, "Inquisition", "{2}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Reveal(Objects::Matching(hand())),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(hand().color(Color::White)),
            },
        ]),
    )
}
