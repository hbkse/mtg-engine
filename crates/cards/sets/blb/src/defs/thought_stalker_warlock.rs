use crate::ids::THOUGHT_STALKER_WARLOCK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thought-Stalker Warlock: Menace (This creature can't be blocked except by two or more creatures.)
// When this creature enters, choose target opponent. If they lost life this turn, they reveal their hand, you choose a nonland card from it, and they discard that card. Otherwise, they discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOUGHT_STALKER_WARLOCK,
        "Thought-Stalker Warlock",
        "{2}{B}",
        &["Lizard", "Warlock"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::if_else(
                Condition::Happened {
                    event: EventFilter::new(EventKind::LifeLost)
                        .with(EventPredicate::PlayerIs(PlayerRef::Target(0))),
                    window: Window::ThisTurn,
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
                Effect::Discard {
                    player: PlayerRef::Target(0),
                    count: Some(Amount::Fixed(1)),
                },
            ),
        )
        .with_text("When this creature enters, choose target opponent. If they lost life this turn, they reveal their hand, you choose a nonland card from it, and they discard that card. Otherwise, they discard a card."),
    )
}
