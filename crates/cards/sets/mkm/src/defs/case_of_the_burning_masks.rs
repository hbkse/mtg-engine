use crate::helpers::*;
use crate::ids::CASE_OF_THE_BURNING_MASKS;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayUntil};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{EventRole, TargetSpec};

// Case of the Burning Masks: When this Case enters, it deals 3 damage to target creature an opponent controls.
// To solve — Three or more sources you controlled dealt damage this turn. (If unsolved, solve at the beginning of your end step.)
// Solved — Sacrifice this Case: Exile the top three cards of your library. Choose one of them. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::case(CASE_OF_THE_BURNING_MASKS, "Case of the Burning Masks", "{1}{R}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creature())],
                Effect::damage(3, 0),
            )
            .with_text("When this Case enters, it deals 3 damage to target creature an opponent controls."),
        )
        // Rules 700.1 / 400.7: each source once, judged by who controlled
        // it as it dealt the damage.
        .to_solve(
            "Three or more sources you controlled dealt damage this turn.",
            Condition::AmountAtLeast {
                amount: Amount::CountDistinct {
                    event: EventFilter::new(EventKind::DamageDealt)
                        .with(EventPredicate::SourceControlledThen(Who::You)),
                    window: Window::ThisTurn,
                    role: EventRole::Source,
                },
                n: 3,
            },
        )
        .solved(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                may_play_top(3, Some(1), PlayUntil::EndOfTurn),
            )
            .with_text("Sacrifice this Case: Exile the top three cards of your library. Choose one of them. You may play that card this turn."),
        )
}
