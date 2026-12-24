use crate::helpers::*;
use crate::ids::SCOLDING_ADMINISTRATOR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scolding Administrator: Menace (This creature can't be blocked except by two or more creatures.)
// Repartee — Whenever you cast an instant or sorcery spell that targets a creature, put a +1/+1 counter on this creature.
// When this creature dies, if it had counters on it, put those counters on up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCOLDING_ADMINISTRATOR, "Scolding Administrator", "{W}{B}", &["Dwarf", "Cleric"], 2, 2)
        .with_keywords(&[Menace])
        .with_ability(
            Ability::triggered(repartee(), vec![], Effect::plus_one_counters_on_self(1))
                .with_text("Repartee — Whenever you cast an instant or sorcery spell that targets a creature, put a +1/+1 counter on this creature."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::this_dies(),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().with_any_counter(),
                },
                vec![TargetSpec::creature().optional()],
                Effect::PutItsCounters {
                    from: Objects::This,
                    on: Objects::Target(0),
                },
            )
            .with_text("When this creature dies, if it had counters on it, put those counters on up to one target creature."),
        )
}
