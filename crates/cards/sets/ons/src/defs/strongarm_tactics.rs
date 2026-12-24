use crate::helpers::*;
use crate::ids::STRONGARM_TACTICS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Strongarm Tactics: Each player discards a card. Then each player who didn't discard a creature card this way loses 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STRONGARM_TACTICS, "Strongarm Tactics", "{1}{B}").spell(
        vec![],
        Effect::seq(vec![
            discard_for(1, PlayerRef::EachPlayer),
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::Not(Box::new(Condition::Happened {
                        event: EventFilter::discarded(Who::Any)
                            .object(
                                ObjectFilter::in_zone(FilterZone::Any)
                                    .with_type(CardType::Creature),
                            )
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        window: Window::ThisResolution,
                    })),
                    lose(4, PlayerRef::ThatPlayer),
                )),
            },
        ]),
    )
}
