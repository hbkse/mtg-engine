use crate::helpers::*;
use crate::ids::HAND_OF_VECNA;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Hand of Vecna: At the beginning of combat on your turn, equipped creature or a creature you control named Vecna gets +X/+X until end of turn, where X is the number of cards in your hand.
// Equip—Pay 1 life for each card in your hand.
// Equip {2}
pub fn card() -> CardDefinition {
    let cards_in_hand = || count(ObjectFilter::card_in_hand().you_control());
    CardDefinition::artifact(HAND_OF_VECNA, "Hand of Vecna", "{3}")
        .legendary()
        .with_subtypes(&["Equipment"])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::Attached,
                        power: cards_in_hand(),
                        toughness: cards_in_hand(),
                    },
                    Effect::Pump {
                        what: Objects::Matching(creatures_you_control().named("Vecna")),
                        power: cards_in_hand(),
                        toughness: cards_in_hand(),
                    },
                ]),
            )
            .with_text("At the beginning of combat on your turn, equipped creature or a creature you control named Vecna gets +X/+X until end of turn, where X is the number of cards in your hand."),
        )
        .with_ability(Ability::equip_with(
            vec![Cost::PayLifeAmount(cards_in_hand())],
            "Pay 1 life for each card in your hand",
            false,
        ))
        .with_ability(Ability::equip("{2}"))
}
