use crate::ids::SEEDTIME;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Seedtime: Cast this spell only during your turn.
// Take an extra turn after this one if an opponent cast a blue spell this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEEDTIME, "Seedtime", "{1}{G}")
        .with_ability(Ability::CastOnly(Condition::YourTurn))
        .spell(
            vec![],
            Effect::when(
                Condition::Happened {
                    event: EventFilter::cast(
                        Who::Opponent,
                        ObjectFilter::spell().color(Color::Blue),
                    ),
                    window: Window::ThisTurn,
                },
                Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![],
                },
            ),
        )
}
