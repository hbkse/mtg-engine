use crate::helpers::*;
use crate::ids::PLANESWALKERS_MIRTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Planeswalker's Mirth: {3}{W}: Target opponent reveals a card at random from their hand. You gain life equal to that card's mana value.
pub fn card() -> CardDefinition {
    let their_hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::enchantment(PLANESWALKERS_MIRTH, "Planeswalker's Mirth", "{2}{W}").with_ability(
        Ability::activated(
            vec![mana("{3}{W}")],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ChooseAtRandom {
                    among: Objects::Matching(their_hand()),
                    filter: their_hand(),
                    count: 1,
                }.named("chosen"),
                Effect::Reveal(Objects::named("chosen")).named("revealed"),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::named("revealed"),
                        what: Quantity::ManaValue,
                    },
                },
            ]),
        )
        .with_text("{3}{W}: Target opponent reveals a card at random from their hand. You gain life equal to that card's mana value."),
    )
}
