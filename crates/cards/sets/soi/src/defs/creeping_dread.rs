use crate::helpers::*;
use crate::ids::CREEPING_DREAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Creeping Dread: At the beginning of your upkeep, each player discards a card. Each opponent who discarded a card that shares a card type with the card you discarded loses 3 life. (Players reveal the discarded cards simultaneously.)
pub fn card() -> CardDefinition {
    // Rule 608.2c: the card you discarded this way.
    let yours = ObjectFilter::card_in_graveyard()
        .you_own()
        .with(Predicate::EventsThisTurn {
            event: Box::new(EventFilter::discarded(Who::You)),
            role: EventRole::Object,
            min: 1,
            max: None,
            window: Window::ThisResolution,
        });
    // Rule 101.4: the discards are simultaneous; each opponent's is judged
    // against yours.
    let matching_discard = Condition::Happened {
        event: EventFilter::new(EventKind::Discarded)
            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer))
            .object(
                ObjectFilter::in_zone(FilterZone::Any).with(Predicate::Shares {
                    quality: SharedQuality::CardType,
                    with: Box::new(yours),
                    same_controller: false,
                    with_each: false,
                }),
            ),
        window: Window::ThisResolution,
    };
    CardDefinition::enchantment(CREEPING_DREAD, "Creeping Dread", "{3}{B}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                discard_for(1, PlayerRef::EachPlayer),
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::when(matching_discard, lose(3, PlayerRef::ThatPlayer))),
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, each player discards a card. Each opponent who discarded a card that shares a card type with the card you discarded loses 3 life."),
    )
}
