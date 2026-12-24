use crate::helpers::*;
use crate::ids::SENGIR_THE_DARK_BARON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::*;

// Sengir, the Dark Baron: Flying
// Whenever another creature dies, put two +1/+1 counters on Sengir.
// Whenever another player loses the game, you gain life equal to that player's life total as the turn began.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    let this_turn = |kind: EventKind| Amount::SumEvents {
        event: EventFilter::new(kind).with(EventPredicate::PlayerIs(PlayerRef::Triggering)),
        window: Window::ThisTurn,
    };
    // Rule 119.2-119.5: a life total changes only by gaining and losing
    // life, so as the turn began it was what it is now without this turn's
    // gains and losses.
    let life_as_turn_began = Amount::Minus(
        Box::new(Amount::LifeOf(PlayerRef::Triggering)),
        Box::new(Amount::Minus(
            Box::new(this_turn(EventKind::LifeGained)),
            Box::new(this_turn(EventKind::LifeLost)),
        )),
    );
    CardDefinition::creature(
        SENGIR_THE_DARK_BARON,
        "Sengir, the Dark Baron",
        "{4}{B}{B}",
        &["Vampire", "Noble"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            plus_one(Objects::This, 2),
        )
        .with_text("Whenever another creature dies, put two +1/+1 counters on Sengir."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::PlayerLost).by(Who::Opponent)),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: life_as_turn_began,
            },
        )
        .with_text("Whenever another player loses the game, you gain life equal to that player's life total as the turn began."),
    )
}
