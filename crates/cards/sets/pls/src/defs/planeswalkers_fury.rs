use crate::helpers::*;
use crate::ids::PLANESWALKERS_FURY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Planeswalker's Fury: {3}{R}: Target opponent reveals a card at random from their hand. This enchantment deals damage equal to that card's mana value to that player. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let their_hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::enchantment(PLANESWALKERS_FURY, "Planeswalker's Fury", "{2}{R}")
        .with_ability(
            Ability::activated(
                vec![mana("{3}{R}")],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(their_hand()),
                        filter: their_hand(),
                        count: 1,
                    }.named("chosen"),
                    Effect::Reveal(Objects::named("chosen")).named("revealed"),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Quantity {
                            of: Objects::named("revealed"),
                            what: Quantity::ManaValue,
                        },
                    },
                ]),
            )
            .activate_only_as_sorcery()
            .with_text("{3}{R}: Target opponent reveals a card at random from their hand. This enchantment deals damage equal to that card's mana value to that player. Activate only as a sorcery."),
        )
}
