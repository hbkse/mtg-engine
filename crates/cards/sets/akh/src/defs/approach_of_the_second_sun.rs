use crate::ids::APPROACH_OF_THE_SECOND_SUN;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;
// If this spell was cast from your hand and you've cast another spell named Approach of the Second Sun this game, you win the game. Otherwise, put Approach of the Second Sun into its owner's library seventh from the top and you gain 7 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        APPROACH_OF_THE_SECOND_SUN,
        "Approach of the Second Sun",
        "{6}{W}",
    )
    .spell(
        vec![],
        Effect::If {
            condition: Condition::All(vec![
                Condition::CastFromHand,
                // Rule 601.2i: spells cast are kept all game.
                Condition::Happened {
                    event: EventFilter::cast(
                        Who::You,
                        ObjectFilter::spell()
                            .named("Approach of the Second Sun")
                            .other(),
                    ),
                    window: Window::ThisGame,
                },
            ]),
            then: Box::new(Effect::win_the_game()),
            otherwise: Some(Box::new(Effect::seq(vec![
                Effect::PutIntoLibrary {
                    what: Objects::This,
                    position: LibraryPosition::NthFromTop(7),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(7),
                },
            ]))),
        },
    )
}
