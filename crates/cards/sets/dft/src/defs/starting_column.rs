use crate::helpers::*;
use crate::ids::STARTING_COLUMN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Starting Column: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// {T}: Add one mana of any color.
// Max speed — {T}, Sacrifice this artifact: Draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STARTING_COLUMN, "Starting Column", "{3}")
        .with_ability(Ability::start_your_engines())
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        })))
        .with_ability(Ability::max_speed(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![Effect::draw(2), discard(1)]),
            )
            .with_text(
                "Max speed — {T}, Sacrifice this artifact: Draw two cards, then discard a card.",
            ),
        ))
}
