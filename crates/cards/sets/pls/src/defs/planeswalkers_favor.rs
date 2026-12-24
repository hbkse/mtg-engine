use crate::helpers::*;
use crate::ids::PLANESWALKERS_FAVOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Planeswalker's Favor: {3}{G}: Target opponent reveals a card at random from their hand. Target creature gets +X/+X until end of turn, where X is the revealed card's mana value.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::named("revealed"),
        what: Quantity::ManaValue,
    };
    CardDefinition::enchantment(PLANESWALKERS_FAVOR, "Planeswalker's Favor", "{2}{G}")
        .with_ability(
            Ability::activated(
                vec![mana("{3}{G}")],
                vec![TargetSpec::opponent(), TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(
                            ObjectFilter::card_in_hand()
                                .controlled_by(ControllerFilter::TargetPlayer(0)),
                        ),
                        filter: ObjectFilter::card_in_hand(),
                        count: 1,
                    }.named("chosen"),
                    // Rule 701.20a.
                    Effect::Reveal(Objects::named("chosen")).named("revealed"),
                    Effect::Pump {
                        what: Objects::Target(1),
                        power: x(),
                        toughness: x(),
                    },
                ]),
            )
            .with_text("{3}{G}: Target opponent reveals a card at random from their hand. Target creature gets +X/+X until end of turn, where X is the revealed card's mana value."),
        )
}
