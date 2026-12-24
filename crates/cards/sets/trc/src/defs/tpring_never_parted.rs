use crate::ids::TPRING_NEVER_PARTED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// T'Pring, Never Parted: Kal-if-fee — When T'Pring enters, choose another target creature you control and target creature an opponent controls. You may have the chosen creatures fight each other. Whenever a creature that fought this way dies this turn, you draw a card.
pub fn card() -> CardDefinition {
    // Rule 603.7c: a creature dies once, so one delayed trigger for each.
    let draw_when_it_dies = |target: usize| {
        Effect::delayed(
            DelayedAt::LeavesBattlefield {
                target: Objects::Target(target),
                to_graveyard: true,
                to_exile: false,
                elsewhere: false,
            },
            Effect::draw(1),
        )
        .this_turn()
    };
    CardDefinition::creature(
        TPRING_NEVER_PARTED,
        "T'Pring, Never Parted",
        "{3}{G}{U}",
        &["Vulcan", "Citizen"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::creature().you_control().other(),
                TargetSpec::creature().opponent_controls(),
            ],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Fight {
                        a: Objects::Target(0),
                        b: Objects::Target(1),
                    },
                    // Rule 701.14a: both fought, whatever damage was dealt; neither
                    // did if one of them couldn't (701.14b).
                    Effect::when(
                        Condition::Happened {
                            event: EventFilter::new(EventKind::Fought),
                            window: Window::ThisResolution,
                        },
                        Effect::seq(vec![draw_when_it_dies(0), draw_when_it_dies(1)]),
                    ),
                ])),
            },
        )
        .with_text("Kal-if-fee — When T'Pring enters, choose another target creature you control and target creature an opponent controls. You may have the chosen creatures fight each other. Whenever a creature that fought this way dies this turn, you draw a card."),
    )
}
