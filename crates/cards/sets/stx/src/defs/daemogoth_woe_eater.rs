use crate::helpers::*;
use crate::ids::DAEMOGOTH_WOE_EATER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Daemogoth Woe-Eater: At the beginning of your upkeep, sacrifice a creature.
// When you sacrifice this creature, each opponent discards a card, you draw a card, and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAEMOGOTH_WOE_EATER,
        "Daemogoth Woe-Eater",
        "{1}{B}{B/G}{G}",
        &["Demon"],
        7,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice a creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::attached_self()),
            vec![],
            Effect::seq(vec![
                discard_for(1, PlayerRef::EachOpponent),
                Effect::draw(1),
                Effect::gain_life(2),
            ]),
        )
        .with_text("When you sacrifice this creature, each opponent discards a card, you draw a card, and you gain 2 life."),
    )
}
