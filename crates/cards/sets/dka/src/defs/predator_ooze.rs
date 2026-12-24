use crate::ids::PREDATOR_OOZE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Predator Ooze: Indestructible. Whenever this creature attacks, put a +1/+1 counter on it. Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PREDATOR_OOZE, "Predator Ooze", "{G}{G}{G}", &["Ooze"], 1, 1)
        .with_keywords(&[Indestructible])
        .with_ability(Ability::when_attacks(Effect::plus_one_counters_on_self(1)).with_text("Whenever this creature attacks, put a +1/+1 counter on it."))
        .with_ability(Ability::triggered(
            Trigger::dies(ObjectFilter::creature().damaged_by_source()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        ).with_text("Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature."))
}
