use crate::ids::ASTARION_THE_DECADENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::TargetSpec;

// Astarion, the Decadent: Deathtouch, lifelink
// At the beginning of your end step, choose one —
// • Feed — Target opponent loses life equal to the amount of life they lost this turn.
// • Friends — You gain life equal to the amount of life you gained this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASTARION_THE_DECADENT,
        "Astarion, the Decadent",
        "{4}{W}{B}",
        &["Vampire", "Elf", "Rogue"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch, Keyword::Lifelink])
    .with_ability(
        Ability::triggered_modal(
            Trigger::your_end_step(),
            None,
            vec![
                (
                    vec![TargetSpec::opponent()],
                    Effect::LoseLife {
                        player: PlayerRef::Target(0),
                        amount: Amount::SumEvents {
                            event: EventFilter::new(EventKind::LifeLost)
                                .with(EventPredicate::PlayerIs(PlayerRef::Target(0))),
                            window: Window::ThisTurn,
                        },
                    },
                ),
                (
                    vec![],
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::life_gained_this_turn(),
                    },
                ),
            ],
            false,
        )
        .with_text("At the beginning of your end step, choose one —\n• Feed — Target opponent loses life equal to the amount of life they lost this turn.\n• Friends — You gain life equal to the amount of life you gained this turn."),
    )
}
