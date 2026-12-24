use crate::ids::DESECRATION_DEMON;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Desecration Demon: Flying. At the beginning of each combat, any opponent may sacrifice a creature of their choice. If a player does, tap this creature and put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DESECRATION_DEMON,
        "Desecration Demon",
        "{2}{B}{B}",
        &["Demon"],
        6,
        6,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::triggered(
        Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::EachOpponent,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::creature(),
            },
            then: Some(Box::new(Effect::seq(vec![
                Effect::Tap(Objects::This),
                Effect::plus_one_counters_on_self(1),
            ]))),
            otherwise: None,
        },
    ).with_text("At the beginning of each combat, any opponent may sacrifice a creature of their choice. If a player does, tap this creature and put a +1/+1 counter on it."))
}
