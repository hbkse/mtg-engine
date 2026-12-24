use crate::ids::HOARDERS_GREED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Hoarder's Greed: You lose 2 life and draw two cards, then clash with an
// opponent. If you win, repeat this process.
// Rule 608.2c: the process repeats while the clash of each pass is won.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HOARDERS_GREED, "Hoarder's Greed", "{3}{B}").spell(
        vec![],
        Effect::RepeatWhile {
            effect: Box::new(Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(2),
                },
                Effect::draw(2),
                Effect::clash(),
            ])),
            condition: Condition::won_clash_this_process(),
        },
    )
}
