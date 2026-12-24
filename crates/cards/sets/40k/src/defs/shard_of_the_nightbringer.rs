use crate::ids::SHARD_OF_THE_NIGHTBRINGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Shard of the Nightbringer: Flying
// Drain Life — When this creature enters, if you cast it, target opponent loses half their life, rounded up. You gain life equal to the life lost this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHARD_OF_THE_NIGHTBRINGER,
        "Shard of the Nightbringer",
        "{5}{B}{B}{B}",
        &["C'tan"],
        8,
        8,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Half {
                        of: Box::new(Amount::LifeOf(PlayerRef::Target(0))),
                        round_up: true,
                    },
                }
                .named("life"),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::named("life"),
                },
            ]),
        )
        .with_text("Drain Life — When this creature enters, if you cast it, target opponent loses half their life, rounded up. You gain life equal to the life lost this way."),
    )
}
