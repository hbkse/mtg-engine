use crate::helpers::*;
use crate::ids::PLANESWALKERS_SCORN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Planeswalker's Scorn: {3}{B}: Target opponent reveals a card at random from their hand. Target creature gets -X/-X until end of turn, where X is the revealed card's mana value. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let their_hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    let minus_x = || {
        Amount::Scaled(
            Box::new(Amount::Quantity {
                of: Objects::named("revealed"),
                what: Quantity::ManaValue,
            }),
            -1,
        )
    };
    CardDefinition::enchantment(PLANESWALKERS_SCORN, "Planeswalker's Scorn", "{2}{B}")
        .with_ability(
            Ability::activated(
                vec![mana("{3}{B}")],
                vec![TargetSpec::opponent(), TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(their_hand()),
                        filter: their_hand(),
                        count: 1,
                    }.named("chosen"),
                    Effect::Reveal(Objects::named("chosen")).named("revealed"),
                    Effect::Pump {
                        what: Objects::Target(1),
                        power: minus_x(),
                        toughness: minus_x(),
                    },
                ]),
            )
            .activate_only_as_sorcery()
            .with_text("{3}{B}: Target opponent reveals a card at random from their hand. Target creature gets -X/-X until end of turn, where X is the revealed card's mana value. Activate only as a sorcery."),
        )
}
