use crate::ids::FLESHMAD_STEED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fleshmad Steed: Whenever another creature dies, tap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLESHMAD_STEED, "Fleshmad Steed", "{1}{B}", &["Horse"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().other()),
                vec![],
                Effect::Tap(Objects::This),
            )
            .with_text("Whenever another creature dies, tap this creature."),
        )
}
