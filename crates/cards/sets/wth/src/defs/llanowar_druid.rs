use crate::ids::LLANOWAR_DRUID;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Llanowar Druid: {T}, Sacrifice this creature: Untap all Forests.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LLANOWAR_DRUID,
        "Llanowar Druid",
        "{1}{G}",
        &["Elf", "Druid"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::Untap(Objects::Matching(
                ObjectFilter::permanent().subtype("Forest"),
            )),
        )
        .with_text("{T}, Sacrifice this creature: Untap all Forests."),
    )
}
