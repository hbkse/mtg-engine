use crate::ids::NETHERESE_PUZZLE_WARD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Netherese Puzzle-Ward: Focus Beam — At the beginning of your upkeep, roll a d4. Scry X, where X is the result.
// Perfect Illumination — Whenever you roll a die's highest natural result, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NETHERESE_PUZZLE_WARD, "Netherese Puzzle-Ward", "{3}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::roll_die(4, vec![]).named("result"),
                    Effect::scry(Amount::named("result")),
                ]),
            )
            .with_text(
                "Focus Beam — At the beginning of your upkeep, roll a d4. Scry X, where X is the result.",
            ),
        )
        .with_ability(
            Ability::triggered(
                Trigger::rolls_highest_natural(Who::You),
                vec![],
                Effect::draw(1),
            )
            .with_text(
                "Perfect Illumination — Whenever you roll a die's highest natural result, draw a card.",
            ),
        )
}
