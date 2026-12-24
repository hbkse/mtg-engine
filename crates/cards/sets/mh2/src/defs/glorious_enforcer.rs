use crate::ids::GLORIOUS_ENFORCER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::turn::Step;

// Glorious Enforcer: Flying, lifelink
// At the beginning of each combat, if you have more life than an opponent, this creature gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLORIOUS_ENFORCER,
        "Glorious Enforcer",
        "{5}{W}{W}",
        &["Angel"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
            Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(Amount::LifeOf(PlayerRef::Controller)),
                        Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                    ),
                    n: 1,
                }),
            },
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::DoubleStrike),
        )
        .with_text("At the beginning of each combat, if you have more life than an opponent, this creature gains double strike until end of turn."),
    )
}
