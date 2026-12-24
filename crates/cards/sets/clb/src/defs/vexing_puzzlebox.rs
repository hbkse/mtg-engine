use crate::helpers::*;
use crate::ids::VEXING_PUZZLEBOX;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, ManaProduce, Objects};
use mtg_engine_core::target::ObjectFilter;

// Vexing Puzzlebox: Whenever you roll one or more dice, put a number of charge counters on this artifact equal to the result.
// {T}: Add one mana of any color. Roll a d20.
// {T}, Remove 100 charge counters from this artifact: Search your library for an artifact card, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VEXING_PUZZLEBOX, "Vexing Puzzlebox", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::rolls_dice(Who::You),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("charge"),
                    count: Amount::EventAmount,
                },
            )
            .with_text("Whenever you roll one or more dice, put a number of charge counters on this artifact equal to the result."),
        )
        .with_ability(
            tap_mana_ability(Effect::seq(vec![
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                }),
                Effect::roll_die(20, vec![]),
            ]))
            .with_text("{T}: Add one mana of any color. Roll a d20."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("charge"),
                        count: 100,
                    },
                ],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().with_type(CardType::Artifact),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("{T}, Remove 100 charge counters from this artifact: Search your library for an artifact card, put that card onto the battlefield, then shuffle."),
        )
}
