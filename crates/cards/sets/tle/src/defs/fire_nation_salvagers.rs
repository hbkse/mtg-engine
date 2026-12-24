use crate::helpers::*;
use crate::ids::FIRE_NATION_SALVAGERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, FilterZone, TargetSpec};

// Fire Nation Salvagers: Menace
// When this creature enters, put a +1/+1 counter on target creature or Vehicle you control.
// Whenever one or more creatures you control with counters on them deal combat damage to a player, put target creature or Vehicle card from that player's graveyard onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_NATION_SALVAGERS,
        "Fire Nation Salvagers",
        "{3}{B}{B}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_or_vehicle().you_control())],
            plus_counter(0),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature or Vehicle you control."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once per combat damage step.
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(creatures_you_control().with_any_counter())
                    .by(Who::Any)
                    .with(EventPredicate::Combat(true)),
            ),
            vec![TargetSpec::object(
                creature_or_vehicle_card(FilterZone::Graveyard)
                    .owned_by(ControllerFilter::TriggeringPlayer),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("Whenever one or more creatures you control with counters on them deal combat damage to a player, put target creature or Vehicle card from that player's graveyard onto the battlefield under your control."),
    )
}
