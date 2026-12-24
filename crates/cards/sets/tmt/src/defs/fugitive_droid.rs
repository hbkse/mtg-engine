use crate::helpers::*;
use crate::ids::FUGITIVE_DROID;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fugitive Droid: This creature can't be blocked if an artifact entered the battlefield under your control this turn.
// {U}, Sacrifice this creature: Counter target spell that targets an artifact or creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FUGITIVE_DROID,
        "Fugitive Droid",
        "{U}",
        &["Robot", "Scientist"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::as_long_as(
        // Rule 110.2: under your control as it entered.
        Condition::happened_this_turn(
            EventFilter::enters(ObjectFilter::permanent().with_type(CardType::Artifact))
                .by(Who::You),
        ),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::spell().targeting(artifact_or_creature().you_control()),
            )],
            Effect::counter(0),
        )
        .with_text("{U}, Sacrifice this creature: Counter target spell that targets an artifact or creature you control."),
    )
}
