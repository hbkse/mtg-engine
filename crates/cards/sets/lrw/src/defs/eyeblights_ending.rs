use crate::ids::EYEBLIGHTS_ENDING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Eyeblight's Ending: Destroy target non-Elf creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EYEBLIGHTS_ENDING, "Eyeblight's Ending", "{2}{B}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Elf"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().not_subtype("Elf"),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
