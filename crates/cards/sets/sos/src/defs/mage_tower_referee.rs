use crate::ids::MAGE_TOWER_REFEREE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Mage Tower Referee: Whenever you cast a multicolored spell, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MAGE_TOWER_REFEREE, "Mage Tower Referee", "{2}")
        .also_type(Creature)
        .with_subtypes(&["Construct"])
        .with_pt(2, 1)
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().multicolored()),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text(
                "Whenever you cast a multicolored spell, put a +1/+1 counter on this creature.",
            ),
        )
}
