use crate::ids::KWAIN_ITINERANT_MEDDLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Kwain, Itinerant Meddler: {T}: Each player may draw a card, then each player who drew a card this way gains 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KWAIN_ITINERANT_MEDDLER, "Kwain, Itinerant Meddler", "{W}{U}", &["Rabbit", "Wizard"], 1, 3)
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::each_chooses(PlayerRef::EachPlayer, Effect::Optional {
                            effect: Box::new(Effect::DrawCards {
                                player: PlayerRef::ThatPlayer,
                                count: Amount::Fixed(1),
                            }),
                        }),
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::when(
                        Condition::Happened {
                            event: EventFilter::drew(Who::Any)
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisResolution,
                        },
                        Effect::GainLife {
                            player: PlayerRef::ThatPlayer,
                            amount: Amount::Fixed(1),
                        },
                    )),
                },
            ]),
        )
        .with_text("{T}: Each player may draw a card, then each player who drew a card this way gains 1 life."),
    )
}
