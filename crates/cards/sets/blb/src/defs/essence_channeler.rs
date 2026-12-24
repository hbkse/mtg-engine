use crate::helpers::*;
use crate::ids::ESSENCE_CHANNELER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Essence Channeler: As long as you've lost life this turn, this creature has flying and vigilance.
// Whenever you gain life, put a +1/+1 counter on this creature.
// When this creature dies, put its counters on target creature you control.
pub fn card() -> CardDefinition {
    let lost_life = || Condition::happened_this_turn(EventFilter::life_lost(Who::You));
    CardDefinition::creature(
        ESSENCE_CHANNELER,
        "Essence Channeler",
        "{1}{W}",
        &["Bat", "Cleric"],
        2,
        1,
    )
    .with_ability(self_static(
        lost_life(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
    .with_ability(self_static(
        lost_life(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature().you_control()],
            Effect::PutItsCounters {
                from: Objects::This,
                on: Objects::Target(0),
            },
        )
        .with_text("When this creature dies, put its counters on target creature you control."),
    )
}
