use crate::helpers::*;
use crate::ids::GOLIATH_HATCHERY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::turn::Step;

// Goliath Hatchery: When this enchantment enters, create two 3/3 green Phyrexian Beast creature tokens with toxic 1. (Players dealt combat damage by them also get a poison counter.)
// Corrupted — At the beginning of your upkeep, if an opponent has three or more poison counters, choose a creature you control, then draw cards equal to its total toxic value.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GOLIATH_HATCHERY, "Goliath Hatchery", "{4}{G}{G}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("one", token_ids::PHYREXIAN_BEAST_3_3_GREEN),
                2,
            ))
            .with_text("When this enchantment enters, create two 3/3 green Phyrexian Beast creature tokens with toxic 1."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::Upkeep, Who::You),
                corrupted(),
                vec![],
                Effect::seq(vec![
                    Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1).named("chosen"),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::Quantity {
                            of: Objects::named("chosen"),
                            what: Quantity::TotalToxicValue,
                        },
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, if an opponent has three or more poison counters, choose a creature you control, then draw cards equal to its total toxic value."),
        )
}
