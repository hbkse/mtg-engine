use crate::helpers::*;
use crate::ids::MAGNETIC_THEFT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Magnetic Theft: Attach target Equipment to target creature. (Control of the Equipment doesn't change.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAGNETIC_THEFT, "Magnetic Theft", "{R}").spell(
        vec![
            TargetSpec::object(equipment()),
            TargetSpec::creature().separate_word(),
        ],
        Effect::Attach {
            what: Objects::Target(0),
            to: Objects::Target(1),
        },
    )
}
