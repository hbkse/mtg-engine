use crate::ids::THE_SPEED_DEMON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// The Speed Demon: Flying, trample
// Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// At the beginning of your end step, you draw X cards and lose X life, where X is your speed.
pub fn card() -> CardDefinition {
    let speed = || Amount::Speed(PlayerRef::Controller);
    CardDefinition::creature(
        THE_SPEED_DEMON,
        "The Speed Demon",
        "{3}{B}{B}",
        &["Demon"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::Keyword(Keyword::Flying))
    .with_ability(Ability::Keyword(Keyword::Trample))
    .with_ability(Ability::start_your_engines())
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: speed(),
                },
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: speed(),
                },
            ]),
        )
        .with_text("At the beginning of your end step, you draw X cards and lose X life, where X is your speed."),
    )
}
