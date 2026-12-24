use crate::ids::WIDESPREAD_PANIC;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Widespread Panic: Whenever a spell or ability causes its controller to shuffle their library, that player puts a card from their hand on top of their library.
pub fn card() -> CardDefinition {
    // The player who shuffled is the controller of what caused it.
    let own = |who: Who| {
        Trigger::On(
            EventFilter::new(EventKind::Shuffled)
                .by(who)
                .with(EventPredicate::CauseControlledBy(who)),
        )
    };
    CardDefinition::enchantment(WIDESPREAD_PANIC, "Widespread Panic", "{2}{R}").with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![own(Who::You), own(Who::Opponent)]),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Triggering,
                from: CardSource::HandOf(PlayerRef::Triggering),
                filter: ObjectFilter::card_in_hand(),
                min: 1,
                max: 1,
                destination: CardDestination::TopOfLibrary,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("Whenever a spell or ability causes its controller to shuffle their library, that player puts a card from their hand on top of their library."),
    )
}
