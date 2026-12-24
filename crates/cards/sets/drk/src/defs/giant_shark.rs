use crate::helpers::*;
use crate::ids::GIANT_SHARK;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Giant Shark: This creature can't attack unless defending player controls an Island.
// Whenever this creature blocks or becomes blocked by a creature that has been dealt damage this turn, this creature gets +2/+0 and gains trample until end of turn.
// When you control no Islands, sacrifice this creature.
pub fn card() -> CardDefinition {
    let island = || ObjectFilter::permanent().subtype("Island");
    let damaged = || {
        ObjectFilter::creature()
            .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object)
    };
    CardDefinition::creature(GIANT_SHARK, "Giant Shark", "{5}{U}", &["Shark"], 4, 4)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::cant_attack_unless_defending_player_controls(island()),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        blocked: Some(damaged()),
                    },
                    Trigger::BecomesBlocked {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        by: Some(damaged()),
                    },
                ]),
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(2, 0),
                    Effect::gain_keyword(Objects::This, Keyword::Trample),
                ]),
            )
            .with_text("Whenever this creature blocks or becomes blocked by a creature that has been dealt damage this turn, this creature gets +2/+0 and gains trample until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::State(Condition::Not(Box::new(control_at_least(island(), 1)))),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("When you control no Islands, sacrifice this creature."),
        )
}
