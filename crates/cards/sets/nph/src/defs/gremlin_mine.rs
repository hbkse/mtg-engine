use crate::helpers::*;
use crate::ids::GREMLIN_MINE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Gremlin Mine: {1}, {T}, Sacrifice this artifact: It deals 4 damage to target artifact creature.
// {1}, {T}, Sacrifice this artifact: Remove up to four charge counters from target noncreature artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GREMLIN_MINE, "Gremlin Mine", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
                )],
                Effect::damage(4, 0),
            )
            .with_text("{1}, {T}, Sacrifice this artifact: It deals 4 damage to target artifact creature."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .not_type(CardType::Creature),
                )],
                // "Up to four": choose 0 to 4; fewer charge counters means
                // all of them go (rule 122.1), other kinds stay.
                Effect::seq(vec![
                    Effect::ChooseNumber {
                        min: 0,
                        max: Some(Amount::Fixed(4)),
                    },
                    Effect::RemoveCounters {
                        from: Objects::Target(0),
                        counter: named("charge"),
                        count: Amount::ChosenNumber,
                    },
                ]),
            )
            .with_text("{1}, {T}, Sacrifice this artifact: Remove up to four charge counters from target noncreature artifact."),
        )
}
