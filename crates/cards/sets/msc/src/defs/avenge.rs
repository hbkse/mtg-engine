use crate::ids::AVENGE;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;

// Avenge: This spell costs {2} less to cast if a player attacked you during their last turn.
// Destroy all creatures. You gain 1 life for each creature destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AVENGE, "Avenge", "{4}{W}{W}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::Happened {
                    // A creature declared attacking you, not a planeswalker
                    // or battle (508.1b).
                    event: EventFilter::attacked(Who::Any)
                        .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer))
                        .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::Controller)),
                    window: Window::ThatPlayersLastTurn,
                }),
            }),
        })
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())).named("destroyed"),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::named("destroyed"),
                },
            ]),
        )
}
