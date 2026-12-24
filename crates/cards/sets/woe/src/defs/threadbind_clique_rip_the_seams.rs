use crate::ids::THREADBIND_CLIQUE_RIP_THE_SEAMS;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Threadbind Clique: Flying
// // Rip the Seams: Destroy target tapped creature. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THREADBIND_CLIQUE_RIP_THE_SEAMS,
        "Threadbind Clique",
        "{3}{U}",
        &["Faerie"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_adventure(
        CardDefinition::instant(THREADBIND_CLIQUE_RIP_THE_SEAMS, "Rip the Seams", "{2}{W}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
                Effect::Destroy(Objects::Target(0)),
            ),
    )
}
