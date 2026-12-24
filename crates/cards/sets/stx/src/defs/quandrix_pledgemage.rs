use crate::helpers::*;
use crate::ids::QUANDRIX_PLEDGEMAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Quandrix Pledgemage: Magecraft — Whenever you cast or copy an instant or sorcery spell, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(QUANDRIX_PLEDGEMAGE, "Quandrix Pledgemage", "{1}{G/U}{G/U}", &["Merfolk", "Druid"], 2, 2)
        .with_ability(
            Ability::triggered(magecraft(), vec![], Effect::plus_one_counters_on_self(1))
                .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, put a +1/+1 counter on this creature."),
        )
}
