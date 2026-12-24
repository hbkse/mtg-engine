use crate::helpers::*;
use crate::ids::ATMOSPHERE_SURGEON;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Atmosphere Surgeon: Whenever you cast a noncreature spell, put an oil counter on this creature.
// Remove an oil counter from this creature: Target creature gains flying until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATMOSPHERE_SURGEON,
        "Atmosphere Surgeon",
        "{1}{U}",
        &["Phyrexian", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            put_counters(Objects::This, oil(), 1),
        )
        .with_text("Whenever you cast a noncreature spell, put an oil counter on this creature."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::RemoveCounters {
                counter: oil(),
                count: 1,
            }],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("Remove an oil counter from this creature: Target creature gains flying until end of turn. Activate only as a sorcery."),
    )
}
