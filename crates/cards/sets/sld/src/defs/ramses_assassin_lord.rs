use crate::ids::RAMSES_ASSASSIN_LORD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Ramses, Assassin Lord: Deathtouch
// Other Assassins you control get +1/+1.
// Whenever a player loses the game, if they were attacked this turn by an Assassin you controlled, you win the game.
pub fn card() -> CardDefinition {
    let assassins = || ObjectFilter::permanent().subtype("Assassin").you_control();
    CardDefinition::creature(
        RAMSES_ASSASSIN_LORD,
        "Ramses, Assassin Lord",
        "{2}{U}{B}",
        &["Human", "Assassin"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::anthem(assassins().other(), 1, 1))
    // Rule 104.2a: with two players, the other one has won already when a
    // player loses.
    .with_ability(
        Ability::triggered_if(
            Trigger::On(EventFilter::new(EventKind::PlayerLost)),
            Condition::happened_this_turn(
                EventFilter::new(EventKind::Attacked)
                    .with(EventPredicate::Object(assassins()))
                    .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::Triggering)),
            ),
            vec![],
            Effect::WinGame {
                player: PlayerRef::Controller,
            },
        )
        .with_text("Whenever a player loses the game, if they were attacked this turn by an Assassin you controlled, you win the game."),
    )
}
