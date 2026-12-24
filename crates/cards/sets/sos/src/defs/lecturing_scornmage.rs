use crate::helpers::*;
use crate::ids::LECTURING_SCORNMAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Lecturing Scornmage: Repartee — Whenever you cast an instant or sorcery spell that targets a creature, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LECTURING_SCORNMAGE, "Lecturing Scornmage", "{B}", &["Human", "Warlock"], 1, 1)
        .with_ability(
            Ability::triggered(repartee(), vec![], Effect::plus_one_counters_on_self(1))
                .with_text("Repartee — Whenever you cast an instant or sorcery spell that targets a creature, put a +1/+1 counter on this creature."),
        )
}
