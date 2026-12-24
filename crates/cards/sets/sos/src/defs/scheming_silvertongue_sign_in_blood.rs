use crate::ids::SCHEMING_SILVERTONGUE_SIGN_IN_BLOOD;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Scheming Silvertongue: Flying, lifelink
// At the beginning of your second main phase, if you gained 2 or more life this turn, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Sign in Blood: Target player draws two cards and loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCHEMING_SILVERTONGUE_SIGN_IN_BLOOD,
        "Scheming Silvertongue",
        "{1}{B}",
        &["Vampire", "Warlock"],
        1,
        3,
    )
    .with_keywords(&[Flying, Lifelink])
    .with_ability(
        Ability::triggered_if(
            // Rule 505.1a: the first postcombat main phase is the second main
            // phase, a later one isn't.
            Trigger::On(
                EventFilter::new(EventKind::StepBegan)
                    .with(EventPredicate::Step(Step::PostcombatMain))
                    .by(Who::You)
                    .with(EventPredicate::Nth(1)),
            ),
            Condition::AmountAtLeast {
                amount: Amount::life_gained_this_turn(),
                n: 2,
            },
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text("At the beginning of your second main phase, if you gained 2 or more life this turn, this creature becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(SCHEMING_SILVERTONGUE_SIGN_IN_BLOOD, "Sign in Blood", "{B}{B}").spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(2),
                },
            ]),
        ),
    )
}
