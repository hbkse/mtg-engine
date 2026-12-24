use crate::helpers::*;
use crate::ids::PROFANE_TRANSFUSION;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Profane Transfusion: Two target players exchange life totals. You create an X/X colorless Horror artifact creature token, where X is the difference between those players' life totals.
pub fn card() -> CardDefinition {
    let life = |i: usize| Box::new(Amount::LifeOf(PlayerRef::Target(i)));
    let lead = |a: usize, b: usize| Amount::Minus(life(a), life(b));
    // Whichever total is greater, once they're exchanged (rule 608.2c).
    let difference = Amount::IfElse {
        condition: Box::new(Condition::AmountAtLeast {
            amount: lead(0, 1),
            n: 0,
        }),
        then: Box::new(lead(0, 1)),
        otherwise: Box::new(lead(1, 0)),
    };
    CardDefinition::sorcery(PROFANE_TRANSFUSION, "Profane Transfusion", "{6}{B}{B}{B}").spell(
        vec![
            TargetSpec::player(),
            TargetSpec::player().different_from_target(0),
        ],
        Effect::seq(vec![
            Effect::ExchangeLifeTotals {
                a: PlayerRef::Target(0),
                b: PlayerRef::Target(1),
            },
            // Rule 608.2b: with either player an illegal target by now,
            // their life total can't be read, so there's no X and no token.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::CountPlayers {
                        players: PlayerRef::EachTargetPlayer,
                        condition: Box::new(Condition::All(vec![])),
                    },
                    n: 2,
                },
                Effect::sized_tokens(
                    token("cmr", token_ids::HORROR_X_X_COLORLESS),
                    Amount::Fixed(1),
                    difference,
                ),
            ),
        ]),
    )
}
