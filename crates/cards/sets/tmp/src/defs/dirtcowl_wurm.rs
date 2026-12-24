use crate::ids::DIRTCOWL_WURM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};

// Dirtcowl Wurm: Whenever an opponent plays a land, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIRTCOWL_WURM, "Dirtcowl Wurm", "{4}{G}", &["Wurm"], 3, 4)
        .with_ability(
            Ability::triggered(
                Trigger::On(EventFilter::new(EventKind::LandPlayed).by(Who::Opponent)),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Whenever an opponent plays a land, put a +1/+1 counter on this creature."),
        )
}
