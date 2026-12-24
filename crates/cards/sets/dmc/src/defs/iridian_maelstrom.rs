use crate::ids::IRIDIAN_MAELSTROM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Iridian Maelstrom: Destroy each creature that isn't all colors.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IRIDIAN_MAELSTROM, "Iridian Maelstrom", "{W}{U}{B}{R}{G}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature().with(
            Predicate::ColorCount {
                min: None,
                max: Some(4),
            },
        ))),
    )
}
