use crate::ids::CHAOS_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Chaos Dragon: Flying, haste
// This creature attacks each combat if able.
// At the beginning of combat on your turn, each player rolls a d20. If one or more opponents had the highest result, this creature can't attack those players or planeswalkers they control this combat.
pub fn card() -> CardDefinition {
    // An opponent had the highest result, alone or tied with you.
    let opponent_was_highest = Condition::AmountAtLeast {
        amount: Amount::Minus(
            Box::new(Amount::named("the opponent's result")),
            Box::new(Amount::named("your result")),
        ),
        n: 0,
    };
    CardDefinition::creature(CHAOS_DRAGON, "Chaos Dragon", "{1}{R}{R}", &["Dragon"], 4, 4)
        .with_keywords(&[Keyword::Flying, Keyword::Haste])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::seq(vec![
                    // Rule 101.4: it's your turn, so you roll first.
                    Effect::roll_die(20, vec![]).named("your result"),
                    Effect::performed_by(PlayerRef::EachOpponent, Effect::roll_die(20, vec![]))
                        .named("the opponent's result"),
                    Effect::when(
                        opponent_was_highest,
                        Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                            Objects::This,
                            Restriction::CantAttackPlayer {
                                who: Who::Opponent,
                                or_planeswalkers: true,
                            },
                        ))),
                    ),
                ]),
            )
            .with_text("At the beginning of combat on your turn, each player rolls a d20. If one or more opponents had the highest result, this creature can't attack those players or planeswalkers they control this combat."),
        )
}
